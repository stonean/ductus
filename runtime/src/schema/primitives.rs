//! Per-primitive args + result shapes.
//!
//! Mirrors the canonical JSON shapes in each owning spec's data model —
//! `specs/022-deterministic-runtime/data-model.md` for the core primitives,
//! `specs/066-audit-records-and-the-completion-gate/data-model.md` for the audit
//! records and the completion gate, `specs/067-analyze-and-audit-checks/data-model.md` for
//! the checks, and a feature spec's own for a primitive that carries one
//! feature's behavior. Each primitive has an
//! `…Args` struct (also the `clap`-derive shape for the CLI surface) and a
//! `…Result` struct. JSON field names are kebab-case across the surface.

#![allow(clippy::module_name_repetitions, clippy::struct_excessive_bools)]

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::severity::{AnalyzeSeverity, ReviewSeverity};

// -- read-spec ---------------------------------------------------------------

/// Args for `read-spec`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ReadSpecArgs {
    /// Feature directory name under the spec root.
    #[arg(long)]
    pub feature: String,
    /// Whether to populate `sections[].body`.
    #[serde(default)]
    #[arg(long)]
    pub include_body: bool,
}

/// Frontmatter review block.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReviewBlock {
    /// ISO-8601 UTC timestamp of the last `/ductus:review`, if any.
    #[serde(default)]
    pub last_run: Option<String>,
    /// The head `compute-review-scope` returned for the scope the run's passes
    /// read (066 scenario `a-commit-after-the-scope-was-resolved-refuses-the-write`)
    /// — **provenance, not the staleness basis**, exactly as
    /// [`AnalyzeBlock::analyzed_against`] is. Read for two things: the
    /// mechanical-sweep rename exemption, which needs two trees, and the end of
    /// the record's window, `diff-base` to `reviewed-against`, where
    /// `compute-review-scope` starts the next window of a record the gate holds
    /// (spec 079).
    #[serde(default)]
    pub reviewed_against: Option<String>,
    /// Per-path sha256 of the review's **durable contracts** — `scenarios/*.md`
    /// and `data-model.md` — as the run read them from disk.
    ///
    /// The record's description of its own subject. `reviewed_against` cannot
    /// serve that purpose: `/{project}:review` reads the working tree while
    /// that field records a *commit*, so comparing it reported a contract as
    /// changed when the review had read exactly that content and only the
    /// commit had moved.
    ///
    /// `review.md` is deliberately outside the set — it is where this record
    /// lives, so counting it would put each review's own record in the next
    /// review's scope. That is the opposite of the analyze record's set, and
    /// correctly so: it is this command's *output*.
    ///
    /// `spec.md` is outside the set too, but no longer for that reason:
    /// `write-review` stopped touching it when the record moved (spec 057).
    /// See `is_review_contract` for why the exclusion is kept anyway, and what
    /// changing it would cost.
    ///
    /// `None` means no digest was recorded — a pre-digest review, which is
    /// [`RecordFreshness::Undeterminable`]. `Some` of an **empty** map means
    /// the digest was taken and the spec has no durable contracts to digest,
    /// which is genuinely *current*. A bare map cannot tell those apart, and
    /// conflating them would report a spec with no scenarios as unjudgeable
    /// forever.
    ///
    /// The analyze record needs no such wrapper: `spec.md` is always one of
    /// its subjects and must exist for this gate to run at all, so an empty
    /// analyze digest cannot occur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed_digest: Option<std::collections::BTreeMap<String, String>>,
    /// Contracts that exist but could not be read when the digest was taken.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reviewed_unreadable: Vec<String>,
    /// MUST violations from the last review.
    #[serde(default)]
    pub must_violations: u32,
    /// SHOULD violations from the last review.
    #[serde(default)]
    pub should_violations: u32,
    /// Low-confidence findings from the last review.
    #[serde(default)]
    pub low_confidence: u32,
    /// Observations marked as breaking the spec's own contract that the last
    /// review did not fix, each a gating finding left by that run (spec 079).
    /// `None` on a record written before the field existed, which is not zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_breaks: Option<u32>,
    /// Each file the last review left open: a counted violation's, and a contract
    /// break's or a real bug's that the run did not fix, a person did not waive and no
    /// deferral releases (spec 079). The next review's scope holds each, and the record
    /// holds `done` until a review clears it. Empty on a record from before the field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub open_findings: Vec<String>,
    /// Whether the last review left blocking findings.
    #[serde(default)]
    pub blocking: bool,
    /// In-scope files the recorded review reported it read. `None` on every
    /// record written before this field existed, and on any run that stated
    /// nothing. `None` and `Some(0)` are different claims and must never be
    /// collapsed: *did not say* is not *said zero*.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub examined: Option<u32>,
    /// The scope size `write-review` resolved when the record was written —
    /// what `examined` is a claim against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<u32>,
    /// The scope entries the recorded run's passes did not read (spec 081),
    /// empty when they read every entry. `None` on a record whose run stated
    /// nothing, every record from before the field among them: a held record
    /// without it moves no window's start, since an unstated claim is not *read
    /// everything*.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<Vec<String>>,
    /// Feature slug the record belongs to.
    ///
    /// The four fields below existed on only one side of the pre-relocation
    /// split: `review.md`'s own frontmatter carried them and the spec's
    /// `review:` block did not. `check-review-agreement` called them "fields on
    /// only one side" and declined to compare them, which was correct while the
    /// record had two homes. With one home they are simply part of the record,
    /// and carrying them is what keeps the merge from dropping a field (spec
    /// 057, AC12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec: Option<String>,
    /// The sha the review diffed from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff_base: Option<String>,
    /// Review dimensions that did not run this pass, by name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped_passes: Vec<String>,
    /// How the run's **observations** were dispositioned (spec 058). MUST and
    /// SHOULD violations keep their own counts and are fixed, waived or deferred;
    /// this map counts only what maps to no loaded rule.
    ///
    /// `None` means the record predates dispositions, and is **not** zero:
    /// the gate blocks an `in-progress` spec on it rather than reading it as a
    /// run that found nothing, because an old run's observations went to the
    /// inbox and none of them was dispositioned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dispositions: Option<Dispositions>,
    /// The review's fix rounds (spec 078), derived by `write-review` from its
    /// `fix-rounds` argument. This and the four fields below are `None` on a
    /// record whose run stated nothing about its fixes — every record written
    /// before the loop existed among them — which is not zero rounds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix_rounds: Option<u32>,
    /// Rounds an independent agent re-read to completion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub re_reads: Option<u32>,
    /// Rounds the diff check verified against a re-read's prescriptions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff_checked: Option<u32>,
    /// Rounds that needed a re-read and have none finished. The gate blocks
    /// while this exceeds the waivers in [`Self::round_waivers`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_re_read: Option<u32>,
    /// Whether the re-read budget stopped the loop: at least the budget's
    /// re-reads (`start-fix-rounds`' `budget`) found a MUST or SHOULD, and the
    /// last one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget_stop: Option<bool>,
    /// The waiver of each un-re-read round that carries one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub round_waivers: Vec<RoundWaiver>,
    /// `true` while the run's fix-round loop is open: written by its first
    /// `write-review`, omitted by its last (spec 079, AC14). A record with no
    /// such field is an older one or a `ductus exec` run, which has no loop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fix_rounds_open: Option<bool>,
    /// How many acceptance criteria the run's criteria step judged (spec 066).
    /// `None` on a record whose run judged none, every record from before
    /// the field among them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_judged: Option<u32>,
    /// How many of those it judged met.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_met: Option<u32>,
    /// The label of each criterion it judged not met, or `#{index}` for one
    /// with no label. A not-met criterion sets `blocking`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub criteria_not_met: Vec<String>,
    /// Each criterion it judged met, by the digest of its text with the tick
    /// and label normalized (`criterion_verdicts::digest`). `None` when the run
    /// judged none, so a criterion ticked before the field has no verdict.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_verdicts: Option<Vec<CriterionVerdictRecord>>,
    /// The rule IDs `[[review.disabled-rules]]` stood down when the run was
    /// recorded, sorted (spec 025, AC23). Empty when none, every record from
    /// before the field among them, since no rule could be disabled then. A run
    /// that recorded a skipped pass or a budget stop, or left a code entry
    /// unread while a re-enable is owed, records the union with the set the
    /// record at HEAD named, so it never clears a re-enabled rule's owed review
    /// (`re_enabled::to_record`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_rules: Vec<String>,
    /// The rule-file basenames `[[review.disabled-rule-files]]` stood down when
    /// the run was recorded, sorted (spec 025, AC23). A spec's record always
    /// states it, an empty list when none, so `None` marks a record written
    /// before the field, whose set `compute-review-scope` reads from the
    /// configuration at its `reviewed-against`. The project record has none. A
    /// run cut short, as for `disabled-rules`, records the union with the set
    /// the record at HEAD named (`re_enabled::to_record`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_rule_files: Option<Vec<String>>,
}

/// One criterion a review judged met, as its record keeps it (spec 066):
/// the digest of its text, which decides whether the verdict still holds, and
/// its label for a reader, absent for a criterion with none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CriterionVerdictRecord {
    /// The criterion's `AC{n}` label, when it carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Lowercase-hex sha256 of the criterion's text, tick and label removed.
    pub digest: String,
}

/// One acceptance criterion's verdict from `/{project}:review`'s criteria
/// step, as `write-review` takes it (spec 066). Exactly one of `label` and
/// `index` addresses the criterion.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CriterionVerdict {
    /// The criterion's `AC{n}` label. Preferred: it survives an insertion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The criterion's 0-based position in body order, for one with no label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
    /// Whether the code meets the criterion.
    pub met: bool,
    /// The evidence for a met verdict or the reason for a not-met one,
    /// rendered in the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// The waiver of a fix round that was not re-read (spec 078): the operator's
/// reason for declining the re-read, or the `[review] re-reads-off` reason
/// with the config file as `waived-by`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RoundWaiver {
    /// The round's position in the run, from 1.
    pub round: u32,
    /// Why the round was not re-read. A blank reason waives nothing.
    pub reason: String,
    /// Who waived it — `decided-by`, or the config file for the switch.
    pub waived_by: String,
    /// When: the run's `last-run`.
    pub waived_at: String,
}

/// How a fix round of a `/{project}:review` run was checked (spec 078).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum FixRoundCheck {
    /// `brief-re-read`'s `exempt`: no changed path is left to re-read, each one
    /// exempt, changed only by commits another spec claims, or named with a name
    /// that is not UTF-8 (spec 083, AC31), so no re-read.
    Exempt,
    /// An independent agent re-read the round and finished.
    ReRead,
    /// The round applied only a re-read's prescriptions, and
    /// `check-prescriptions` matched them.
    DiffChecked,
    /// The round needed a re-read and has none finished: none was started,
    /// one did not finish, or a primitive the round relied on failed.
    NotReRead,
}

/// What a finished re-read found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ReReadOutcome {
    /// No MUST or SHOULD.
    Clean,
    /// At least one MUST or SHOULD.
    Findings,
}

/// One fix round of a review run, an entry of `write-review`'s `fix-rounds`.
/// Unknown fields are refused, so a misspelled `reason` cannot drop a waiver.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct FixRound {
    /// How the round was checked.
    pub check: FixRoundCheck,
    /// What the re-read found: required on a `re-read`, refused elsewhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<ReReadOutcome>,
    /// The operator's reason for not re-reading the round, which waives it:
    /// allowed only on a `not-re-read`, and requires `decided-by`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The paths `brief-re-read` left out of the round, as only another spec's
    /// commits changed them (spec 079, AC3). The record names each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<String>,
}

/// How a run's findings were dispositioned — the counts both audit records
/// carry under `dispositions:` (spec 058).
///
/// Every field is **required**. A map missing one of them makes the whole
/// record unreadable rather than defaulting the absent count to zero, because
/// a defaulted `undispositioned: 0` would read as every finding decided.
///
/// `deferred` and `waived` also read the names a record written before spec
/// 076 carries, `routed` and `discarded`, so that record keeps parsing until
/// its writer next runs; the map is always rendered with the current names. A
/// map carrying both a name and its alias does not parse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct Dispositions {
    /// Findings fixed in the run. A fixed finding is gone from the re-check,
    /// so it is counted from the run's first pass.
    pub fixed: u32,
    /// Live findings deferred to the work that will address them — this run,
    /// or by a stored decision the run matched.
    #[serde(alias = "routed")]
    pub deferred: u32,
    /// Live findings waived with a recorded reason — this run, or by a stored
    /// decision the run matched.
    #[serde(alias = "discarded")]
    pub waived: u32,
    /// Live findings with no disposition. Recorded and reported; the gate
    /// does not read it, since only a gating finding holds `done`, and a review's
    /// open real bug does so through `open-findings` (spec 079, AC34).
    pub undispositioned: u32,
}

/// What a run did with one finding (spec 058).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum DispositionOutcome {
    /// Fixed in the run.
    Fixed,
    /// To be addressed later by the work its `target`, `work-item` or both
    /// name (spec 076).
    Deferred,
    /// Not to be addressed; `reason` says why (spec 076).
    Waived,
    /// No decision was made. The default, so a caller that supplies no
    /// disposition — the exec walker, which has no operator to ask — records
    /// the finding as owed rather than as handled.
    #[default]
    Undispositioned,
}

/// One finding's disposition: the outcome, plus the companion that makes it
/// auditable — a deferral's `target` or `work-item` or both, a waiver's
/// `reason`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct Disposition {
    /// What was done.
    #[serde(default)]
    pub outcome: DispositionOutcome,
    /// The pipeline work a deferral names, repo-relative: a scenario, a
    /// `tasks.md`, a `spec.md`, a feature directory, or a rule file. A
    /// deferral names it, a `work-item`, or both (spec 076).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// The task a deferral names, by number, in the `tasks.md` `target` is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// An external work-item ID — a Jira issue key, a GitLab work item. One
    /// line, stored exactly as given, and never read (spec 076).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work_item: Option<String>,
    /// Why the finding is not addressed. Required when `outcome` is
    /// `waived`; optional on a deferral.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The disposition rule decided this, no person: a mechanical fix, or a
    /// waiver of what the rule does not fix (spec 079, AC34 and AC32). Allowed
    /// only with `fixed` or `waived`, and a waiver records `decided-by: rule`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_rule: bool,
}

/// The outcome a stored decision records. `fixed` is never stored — a fixed
/// finding stops firing — and `undispositioned` is never stored, because it is
/// the absence of a decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionOutcome {
    /// The finding will be addressed by the work its `target`, `work-item` or
    /// both name.
    Deferred,
    /// The finding will not be addressed; `reason` says why.
    Waived,
}

/// A stored decision as `process-decisions` reports it, and as a writer is
/// told to prune it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DecisionRef {
    /// The finding key: `{family} — {message}` for analyze; for review, the
    /// observation's rendered line, or `` rule {rule-id} at {file} in `{site}` ``
    /// for a MUST or SHOULD violation.
    pub key: String,
    /// The number of findings sharing a violation's key when it was decided,
    /// lowered by a run that matches it to fewer and never raised; absent on an
    /// observation's and an analyze finding's decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covers: Option<u32>,
    /// What was decided.
    pub outcome: DecisionOutcome,
    /// The pipeline work a deferral names, when `outcome` is `deferred`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// The task a deferral names, by number, in its `tasks.md` target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// The external work-item ID a deferral names, as given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work_item: Option<String>,
    /// The decision's reason: required when `outcome` is `waived`, optional on
    /// a deferral.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The disposition rule made this decision, so it is stamped `decided-by:
    /// rule`, and a person's stored decision for the same key wins over it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_rule: bool,
}

/// The tier a stored `finding` verdict was counted in (spec 082).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum FindingTier {
    /// Counted in `blocking-findings`.
    Must,
    /// Counted in `advisory`.
    Should,
}

/// One fired rule's verdict, as `analysis.md`'s `rule-verdicts` stores it and
/// `write-analysis` takes it (spec 082).
///
/// A rule that did not fire has no verdict: its absence from the map, with its
/// file's `rule-digest` current, is the record of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "verdict", rename_all = "kebab-case")]
pub enum RuleVerdict {
    /// The rule's trigger fires and the spec already addresses it. `cite`
    /// names the design subject and heading that does, as `<path>#<Heading>`,
    /// so a later run can test the judgment; `write-analysis` checks that it
    /// resolves.
    Addressed {
        /// `<path>#<Heading>` within the feature directory.
        cite: String,
    },
    /// The rule's trigger fires and the spec does not meet it. The tier the
    /// finding was counted in is stored, as `tier`, and it is the one a later
    /// run reports and floors it in, not the tier the rule's current text
    /// states.
    Finding {
        /// The tier the finding was counted in: `must` is a Blocking finding
        /// and `should` an Advisory one. It is the finding's own severity, as
        /// the run counted it, which is not always its rule's text tier (a
        /// rule carrying MUST and SHOULD can fail on its SHOULD clause), and a
        /// run that reuses the verdict reports it in this tier.
        tier: FindingTier,
        /// `<path>#<Heading>`, where the finding applies.
        at: String,
        /// One line saying what is wrong, reported again by a run that reuses
        /// the verdict.
        message: String,
    },
    /// The rule's trigger fires and the spec's `## Applicable Rules` holds a
    /// departure entry for it (spec 073): decided in advance, so neither a
    /// finding nor a pass. The host supplies the bare `{verdict: waived}`,
    /// since whether the trigger fires is its judgment; `write-analysis`
    /// refuses it for a rule with no entry and fills every other field from
    /// the entry on every write, so none can be fabricated or go stale.
    Waived {
        /// The entry's `reason:`.
        #[serde(default)]
        reason: String,
        /// The author email of the commit that introduced the entry, or
        /// `unattributed` when history cannot say.
        #[serde(default, rename = "decided-by")]
        decided_by: String,
        /// That commit's author time, RFC 3339 UTC; absent when
        /// `decided-by` is `unattributed`.
        #[serde(
            default,
            rename = "decided-at",
            skip_serializing_if = "Option::is_none"
        )]
        decided_at: Option<String>,
        /// The entry's `cited:` anchor, absent when it has none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cited: Option<String>,
    },
}

impl RuleVerdict {
    /// The bare `waived` verdict a host supplies: every field is the
    /// runtime's to fill from the departure entry.
    #[must_use]
    pub fn bare_waived() -> Self {
        Self::Waived {
            reason: String::new(),
            decided_by: String::new(),
            decided_at: None,
            cited: None,
        }
    }
}

/// The analyze record, parsed from `analysis.md`'s frontmatter — the durable
/// record that `/ductus:analyze` ran, and what it found.
///
/// The counterpart to [`ReviewBlock`], and it exists because there was no
/// counterpart. `check-review-gate` read the `review:` block, Family 19
/// checked review freshness, and nothing recorded the *other* gate at all —
/// so a spec that had passed both gates and one that had passed only the
/// review were byte-identical on disk. The pipeline is
/// `implement → review → analyze → done`, and half of it left no trace,
/// which meant the only thing standing between a spec and a skipped audit
/// was whoever remembered — the diligence dependency §design-principles
/// rejects.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AnalyzeBlock {
    /// ISO-8601 UTC timestamp of the last `/ductus:analyze`, if any.
    #[serde(default)]
    pub last_run: Option<String>,
    /// HEAD sha at the time of the run — **provenance, not the staleness
    /// basis**. Read for two things, each needing a second tree: the
    /// mechanical-sweep rename exemption, and the copy of a changed rule file
    /// the run judged, which stands in only when it digests as
    /// [`Self::rule_digest`] says (spec 088). Staleness itself is
    /// [`Self::analyzed_digest`].
    #[serde(default)]
    pub analyzed_against: Option<String>,
    /// Per-path sha256 of the subject set **as this run read it from disk**,
    /// keyed by path within the feature directory.
    ///
    /// The record's description of its own subject, and the basis of the
    /// staleness comparison. `analyzed_against` cannot serve that purpose:
    /// `/{project}:analyze` reads the working tree while that field records a
    /// *commit*, so using it made the gate block records whose analysis had
    /// genuinely read the current content — see
    /// [`crate::primitives::analyze_subjects`] for the failure and the
    /// measurement.
    ///
    /// `analysis.md` is digested with its own frontmatter excised, because this
    /// record is written after the subjects are read and a digest covering it
    /// could never match. The exclusion moved here with the record (spec 057);
    /// `spec.md` is digested whole.
    ///
    /// Empty means the record predates the field, which is
    /// [`RecordFreshness::Undeterminable`] rather than a match: nothing on
    /// disk says what those runs examined. It clears on the next analyze.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub analyzed_digest: std::collections::BTreeMap<String, String>,
    /// Each loaded rule that fired, with its verdict (spec 082). A loaded rule
    /// in neither this map nor [`Self::unjudged_rules`] did not fire. Absent
    /// when none fired.
    ///
    /// A map that does not parse makes the record unreadable, never an empty
    /// one: a run that read it as holding no verdicts would judge every rule
    /// again without saying so.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rule_verdicts: BTreeMap<String, RuleVerdict>,
    /// Each assessable loaded rule the run neither judged nor reused (spec
    /// 082), counted in `rule-assessments-not-checked`. Absent when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unjudged_rules: Vec<String>,
    /// The rule IDs `[[review.disabled-rules]]` stood down from the run's
    /// judging, sorted (spec 025, AC19), derived by `write-analysis` and
    /// never taken from its caller. The next run judges each rule toggled
    /// since, and each rule naming one. Absent when none, which a record
    /// written before the field means too, since no rule could be disabled.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_rules: Vec<String>,
    /// Each loaded rule file's basename and a digest of its rules' IDs,
    /// Statements and Verifications (spec 082). A file whose digest differs
    /// is compared rule by rule with its copy at `analyzed-against`, so a
    /// stored verdict is current while its rule's own text, and that of each
    /// rule it names, is the text the run judged (spec 088). Empty means no
    /// rule file was loaded or the record predates the field, which yields no
    /// reusable verdict.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rule_digest: BTreeMap<String, String>,
    /// Each section of the design subjects and the first 16 hex characters
    /// of a SHA-256 over its text (spec 082, AC7), keyed `<path>#<Heading>`,
    /// or `<path>` for the text before the file's first heading. A stored
    /// verdict is current while the sections it concerns digest alike. Empty
    /// means no design subject existed or the record predates the field,
    /// which falls back to the whole files.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub section_digest: BTreeMap<String, String>,
    /// Subjects that exist but could not be read when the digest was taken.
    ///
    /// Recorded rather than digested as empty, so a record cannot claim to
    /// have covered a file it could not open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub analyzed_unreadable: Vec<String>,
    /// Hard-fail findings (malformed frontmatter, missing required fields).
    #[serde(default)]
    pub hard_fail: u32,
    /// Blocking findings from the run's blocking tier.
    ///
    /// Named `blocking-findings` rather than `blocking` because this block
    /// also carries the boolean gate flag its sibling `review:` block spells
    /// `blocking`, and two fields differing only in type is the shape a
    /// reader mis-reads.
    #[serde(default)]
    pub blocking_findings: u32,
    /// Advisory findings.
    ///
    /// Recorded but **not** gated on, and the asymmetry with `review:` is
    /// deliberate rather than an oversight. An outstanding SHOULD blocks
    /// `done` because §implement-phase says advisory is not ignorable at the
    /// review gate. Analyze's advisory tier is a different contract: its
    /// members are checks explicitly introduced advisory *with promotion
    /// criteria* — grounding, Applicable-Rules citations, decision drift —
    /// where blocking before the signal is proven is the failure mode each
    /// one names. Gating on them here would promote all of them at once,
    /// past the criteria they each declare.
    #[serde(default)]
    pub advisory: u32,
    /// Targets a family could not examine (the run's `skipped` set).
    ///
    /// The `QUAL-CLAIM-001` field, and the reason this block is not just a
    /// copy of `review:`. A clean analyze is two different states — every
    /// target examined and clean, or some target unexaminable and the rest
    /// clean — and the command's own contract says so: "clean with nothing
    /// skipped is verified-clean, clean with something skipped is partially
    /// examined." A record carrying only the finding counts would collapse
    /// exactly that distinction into the reassuring reading, in the record
    /// a later gate trusts.
    ///
    /// **Read it with [`unexamined_by_reason`], never alone.** A bare total
    /// answers *that* something was unexamined and nothing about what, and
    /// the reasons are not equivalent: `not-a-live-claim` is a correct
    /// exclusion with nothing owed, `artifact-unreadable` is a real failure,
    /// and both increment this counter. A total that conflates them repeats,
    /// one level down, the conflation the field exists to prevent.
    #[serde(default)]
    pub unexamined: u32,
    /// The `unexamined` total broken out over the closed reason set, so the
    /// number is actionable rather than merely present.
    ///
    /// Three classes live in that set; the first two call for opposite
    /// responses:
    ///
    /// - **Excluded by construction** — `not-a-live-claim` (the criterion
    ///   asserts the path is *gone*, so its absence confirms rather than
    ///   contradicts), `ships-to-adopter` (a Shared Files destination or a
    ///   registered agent's scaffold path, which resolves in an adopter's
    ///   tree, not this one), `root-absent`
    ///   (nothing is provable because the path's top-level segment does not
    ///   exist here), `never-existed` (a body path no revision ever held — an
    ///   example or a never-built alternative, a name rather than a file),
    ///   `status-gated` (the two path families do not examine a spec at a
    ///   status other than `in-progress` or `done`, one skip each),
    ///   `gitignored` (a criterion path the
    ///   repository's own ignore rules ignore, local state a fresh clone
    ///   lacks), `anchor-target-unjudgeable` (a reference naming only
    ///   documents absent from this tree). Correct, and nothing is owed.
    /// - **Could not be read** — `target-missing`, `target-unparseable`,
    ///   `no-readable-state`, `outside-project` (a path family's candidate
    ///   whose resolution leaves the project, lexically or through a
    ///   symbolic link, recorded and never probed),
    ///   `anchor-target-unreadable` (a reference whose named document exists
    ///   but could not be read), and
    ///   the gaps no check
    ///   decided on: `referrer-unreadable` (a referrer
    ///   `check-orphaned-references` could not read),
    ///   `rule-citations-not-checked` (citations `check-rule-ids` checked
    ///   against no rule file), `rule-not-installed` (citations of a rule the
    ///   framework ships whose file the project never installed), `rule-assessments-not-checked` (loaded
    ///   rules steps 11 and 12 did not ask about — no Verification, or no
    ///   RFC 2119 keyword to take a tier from — and, on the exec path, a
    ///   step that loaded no rule or named no tier), `rule-file-unreadable`
    ///   (rule files those steps could not read), `unclassified` (a total the
    ///   caller passed with no breakdown, spec 082), and
    ///   `references-not-checked`, `applicable-rules-not-checked`,
    ///   `grounding-not-checked`, `integrity-not-checked`,
    ///   `decision-reasons-not-checked` (the host detection an exec walk never
    ///   runs), and `constitution-unresolved` and
    ///   `constitution-registry-unreadable` (registered shared constitutions
    ///   the run could not load, or a registry it could not read), which
    ///   `write-analysis` derives and never accepts. A real gap in what the
    ///   run could see, and the class worth acting on.
    /// - **The spec's own artifact** — `artifact-unreadable`, a skipped target
    ///   below `done` and a blocking finding at `done`: the one reason that
    ///   escalates.
    ///
    /// Omitted when empty, so a fully-examined run carries no map rather
    /// than a map of zeroes.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unexamined_by_reason: BTreeMap<String, u32>,
    /// Whether the last analysis left findings that hold the spec out of
    /// `done` — `hard-fail` or `blocking-findings` above zero.
    #[serde(default)]
    pub blocking: bool,
    /// How the run's findings were dispositioned, every tier counted (spec
    /// 058). `None` means the record predates dispositions — see
    /// [`ReviewBlock::dispositions`] for why that is not zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dispositions: Option<Dispositions>,
}

// -- discover-rule-files -----------------------------------------------------

/// Args for `discover-rule-files`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct DiscoverRuleFilesArgs {
    /// Surfaces detected by the host's stack detection, consulted ONLY when
    /// `.ductus/config.toml` `[rules] surfaces` is unset. Members are `backend`
    /// and/or `frontend`. When the config key is set it wins; when both are
    /// absent, every recognized surface is loaded.
    #[serde(default)]
    #[arg(long = "detected-surface")]
    pub detected_surfaces: Vec<String>,
    /// Also list each selected file's rules: ID, heading line, tier and
    /// Statement, then each `extra-files` entry's (spec 080). `false` when
    /// absent.
    #[serde(default)]
    #[arg(long)]
    pub rules: bool,
    /// With `rules`, also give each rule's Verification.
    #[serde(default)]
    #[arg(long)]
    pub verification: bool,
    /// Select every rule file in the directory, whatever its suffix and
    /// `[rules] surfaces` say, as `/{project}:analyze` reads them, naming
    /// under `disabled` each file the disabled-rule-files entries stand down
    /// from its judging (spec 025, AC10), and under `disabled-rules` each rule
    /// of the other files a disabled-rules entry stands down (AC11).
    #[serde(default)]
    #[arg(long)]
    pub all: bool,
    /// Repo-relative rule files outside the directory, which review loads
    /// when `AGENTS.md` references them. With `rules`, listed after the
    /// selected files.
    #[serde(default)]
    #[arg(long = "extra-file")]
    pub extra_files: Vec<String>,
    /// With `all` and `rules`, the feature whose `analysis.md` the stored rule
    /// verdicts are read from: the result gains `verdicts`, saying which
    /// rules to judge and which verdicts a run may reuse (spec 082). Without
    /// `all` or `rules` nothing is read, since the files listed are review's
    /// selection, not the rule files an analysis records over, and `verdicts`
    /// is absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
}

/// One rule `discover-rule-files` lists.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct LoadedRule {
    /// Its ID, from its heading.
    pub id: String,
    /// Its heading line, `#` marks included, so its level and any text
    /// beside the ID can be checked without reading the file.
    pub heading: String,
    /// `must` or `should`, from its Statement's RFC 2119 keyword. Absent
    /// when the Statement carries neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
    /// Its Statement, `>` markers stripped and lines joined.
    pub statement: String,
    /// With `verification`, its Verification, when it has one: from its
    /// marker to the rule's next field or heading, a wrapped paragraph joined
    /// with spaces and a table or list keeping its line breaks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verification: Option<String>,
}

/// One rule file's rules.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RuleFileRules {
    /// The file, repo-relative.
    pub file: String,
    /// Its rules in heading order. Empty when it holds no rule heading.
    pub rules: Vec<LoadedRule>,
    /// Under `all`, each heading that opens no rule, in order. A heading the
    /// rule-ID grammar rejects is no rule to the parser, so analyze's
    /// integrity checks judge these for a malformed rule heading (spec 080).
    /// Absent without `all`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_headings: Option<Vec<OtherHeading>>,
}

/// A heading of a rule file that opens no rule.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct OtherHeading {
    /// Its 1-based line.
    pub line: usize,
    /// Its heading line, trimmed, `#` marks included.
    pub heading: String,
    /// The lines under it up to the next heading, blank lines at either end
    /// dropped; empty when none. analyze judges from it whether the heading
    /// heads a rule, reading no rule file (spec 080).
    pub body: String,
}

/// A rule file that could not be read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct UnreadableRuleFile {
    /// The file, repo-relative.
    pub file: String,
    /// Why.
    pub reason: String,
}

/// Result for `discover-rule-files`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DiscoverRuleFilesResult {
    /// Repo-relative rule-file directory that was listed (`framework/rules`
    /// in ductus's own repo, `{specs-root}/rules` in adopters). Empty when
    /// neither exists.
    pub rules_dir: String,
    /// Selected rule-file basenames, sorted, after surface selection and the
    /// disabled-rule-files filter, or every rule file in the directory under
    /// `all`, a disabled one included, since an analysis still reads it.
    /// Absent in the file form, which moves it to the list file, since it
    /// grows with the rule directory (BE-PAYLOAD-001, spec 022).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected: Option<Vec<String>>,
    /// Entries in `selected`, in either form.
    pub selected_count: usize,
    /// Under `all`: the basenames in `selected` that the disabled-rule-files
    /// entries stand down, in directory order, whose rules an analysis does
    /// not judge, so none is in `verdicts` (spec 025, AC10). Absent without
    /// `all`, and in the file form, which moves it to the list file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<Vec<String>>,
    /// Under `all`: entries in `disabled`, in either form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_count: Option<usize>,
    /// The rule IDs `[[review.disabled-rules]]` entries disable among the
    /// files the command judges, sorted: a review's selection, or under `all`
    /// every file but those in `disabled` (spec 025, AC11). An entry whose
    /// rule only files outside those define is a no-op, named in its notice
    /// and not here. `rule-files` still lists each such rule, so a citation
    /// of it resolves (AC17). Absent when empty, and in the file form, which
    /// moves it to the list file, since it grows with the config.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_rules: Vec<String>,
    /// Entries in `disabled-rules`, in either form; absent when zero, so a
    /// call that disables no rule carries neither.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub disabled_rules_count: usize,
    /// Ordered stdout notice lines to emit verbatim: a line per unknown key
    /// in `[rules]` and `[review]` (spec 019), then unrecognized-suffix
    /// warnings, then disabled-rule-file notices, then a line per file its
    /// header gives to analysis alone (spec 020, AC17; none under `all`), then
    /// a line per `[[review.disabled-rules]]` entry in config order (spec 025,
    /// AC11, AC14 and AC15), then
    /// a line per `*.md` entry that is no regular file, then the
    /// `loading rule files: …` line, naming the files the command judges:
    /// under `all`, `selected` less `disabled`. With `rules`, `all` and
    /// `feature`, a feature whose `analysis.md` carries no readable record adds
    /// its notice after that line. Absent in the file form, since
    /// a line per unknown key grows with the config (spec 022).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notices: Option<Vec<String>>,
    /// Entries in `notices`, in either form.
    pub notices_count: usize,
    /// With `rules`: each selected file's rules, then each extra file's.
    /// Absent without `rules`, and in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_files: Option<Vec<RuleFileRules>>,
    /// With `rules`: entries in `rule-files`, in either form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_files_count: Option<usize>,
    /// With `rules`: each file that could not be read, or is not UTF-8
    /// text, with its reason. Absent when empty, and in the file form, which
    /// moves it to the list file, since it grows with the rule directory
    /// (BE-PAYLOAD-001, from 080's analysis).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<UnreadableRuleFile>,
    /// Entries in `unreadable`, in either form; absent when zero, so a call
    /// that read every file carries neither.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unreadable_count: usize,
    /// Where the lists are: in this result, or past the read size in the
    /// file `lists-file` names (spec 080, AC7; `notices`, and so every call,
    /// since spec 022).
    pub form: ListsForm,
    /// In the file form, the file holding `selected` and `notices`, under
    /// `all` `disabled`, `disabled-rules` when `disabled-rules-count` is above
    /// zero, with `rules` its `rule-files` (and `unreadable` when
    /// `unreadable-count` is above zero), and with `verdicts` its `reusable`,
    /// `judge`, `rejudge`, `changed-sections` and `rejudged-files` lists,
    /// whole, from the project root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
    /// With `all`, `rules` and `feature`: which stored rule verdicts a run
    /// may reuse and which rules it must judge (spec 082).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdicts: Option<RuleVerdictsBlock>,
}

/// The stored rule verdicts a `discover-rule-files` call with a `feature`
/// reports (spec 082). A rule in neither list is current and did not fire,
/// unless its file could not be read: those rules are unknown, and their
/// files are named in the result's `unreadable`; or unless the result's
/// `disabled-rules` names it, which no run judges (spec 025, AC19).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RuleVerdictsBlock {
    /// Why nothing is reusable, when nothing is: `no-prior-verdicts`,
    /// `subjects-changed` (a design subject changed and the record carries
    /// no `section-digest`, or one could not be read), `rule-files-changed`
    /// (the rule files loaded are not the set the record's `rule-digest`
    /// names) or `record-unreadable`. Then `judge` holds every assessable
    /// rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Entries in `reusable`, in either form.
    pub reusable_count: usize,
    /// Entries in `judge`, in either form.
    pub judge_count: usize,
    /// Entries in `rejudge`, in either form.
    pub rejudge_count: usize,
    /// Entries in `changed-sections`, in either form.
    pub changed_sections_count: usize,
    /// Each stored fired verdict that stands unless this run's judgment
    /// replaces it: a current one, to report again without judging its rule,
    /// and the carried `addressed` or `waived` verdict of a rule in
    /// `rejudge`. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reusable: Option<Vec<ReusableVerdict>>,
    /// The IDs of the rules to judge in full: those with no current verdict,
    /// in file then heading order. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub judge: Option<Vec<String>>,
    /// The IDs of the rules to judge against `changed-sections` only, in file
    /// then heading order: a not-fired, `addressed` or `waived` verdict that
    /// stands for every other section (AC7). Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rejudge: Option<Vec<String>>,
    /// Each section of the design subjects changed since the prior record,
    /// added and removed ones among them, as `<path>#<Heading>`, or `<path>`
    /// for the text before its first heading, in key order. Every section it
    /// does not name is unchanged. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed_sections: Option<Vec<String>>,
    /// Entries in `rejudged-files`, in either form; absent at zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rejudged_files_count: Option<usize>,
    /// Each changed rule file whose copy at the record's `analyzed-against`
    /// could not stand in for the text the run judged, so every rule of it
    /// is in `judge` (spec 088). Absent when none is, and in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rejudged_files: Option<Vec<RejudgedFile>>,
}

/// One entry of [`RuleVerdictsBlock::rejudged_files`] (spec 088).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RejudgedFile {
    /// The rule file's basename, as the record's `rule-digest` keys it.
    pub file: String,
    /// Why its copy could not stand in: `no-analyzed-against`,
    /// `commit-not-held`, `not-at-commit`, `judged-copy-differs` or
    /// `history-unreadable`.
    pub reason: String,
}

/// One current fired verdict in [`RuleVerdictsBlock::reusable`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReusableVerdict {
    /// The rule's ID.
    pub id: String,
    /// The stored verdict: `verdict` with its `cite` (`addressed`), with its
    /// `tier`, `at` and `message` (`finding`), or with its `reason`,
    /// `decided-by`, `decided-at` and `cited` (`waived`); `tier` is carried
    /// only by a `finding`.
    #[serde(flatten)]
    pub verdict: RuleVerdict,
}

// -- process-waivers ---------------------------------------------------------

/// A currently-firing finding — input to `process-waivers`, one per finding.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct FiredFinding {
    /// Rule ID that fires.
    pub rule: String,
    /// Repo-relative file path where it fires.
    pub file: String,
    /// The narrowest named unit enclosing the finding, or `(top level)`; blank or
    /// absent when the pass named none. A site-less finding still counts but no
    /// stored waiver covers it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// The finding's line range, as on a review finding: findings of one rule, file
    /// and site whose ranges overlap are counted once. Empty means the whole file.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub line_range: String,
}

/// One violation a review's passes produced, in `process-decisions`' `fired-violations`:
/// keyed `` rule {rule-id} at {file} in `{site}` ``, a `decision-key` that is not that key
/// being refused, as `write-review` keys a deferral, and counted as `process-waivers` counts its
/// `fired` (spec 020 AC19).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct FiredViolation {
    /// Rule ID that fires.
    pub rule: String,
    /// Repo-relative file path where it fires.
    pub file: String,
    /// The narrowest named unit enclosing the finding, or `(top level)`; blank or
    /// absent when the pass named none, which keys it with no site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// The finding's line range: findings of one rule, file and site whose ranges
    /// overlap are counted once. Empty means the whole file.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub line_range: String,
    /// The finding's own key, `` rule {rule-id} at {file} in `{site}` ``, or the entry is
    /// refused: no host match keys a finding to another site's deferral.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision_key: Option<String>,
}

/// One anchor of a recorded waiver, in a `process-waivers` result: a
/// `(rule, file, site)` triple, or `(rule, file)` with no site for a departure
/// waiver's path and for an entry recorded before sites. A waiver listing several
/// anchors or paths resolves to one per anchor.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WaiverRef {
    /// Waived rule ID.
    pub rule: String,
    /// Anchored file path.
    pub file: String,
    /// The anchored site; absent on a departure waiver's anchor, which covers every
    /// site in its file, and on one recorded before sites.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// Operator-supplied justification.
    pub reason: String,
}

/// One `--waive` a run takes, in `write-review`'s `new-waivers`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct NewWaiver {
    /// The waived rule's ID.
    pub rule: String,
    /// The operator's justification.
    pub reason: String,
}

/// Args for `relocate-audit-records`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct RelocateAuditRecordsArgs {
    /// Feature directory whose `spec.md` still carries the record blocks.
    #[arg(long)]
    pub feature: String,
}

/// Result of `relocate-audit-records`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RelocateAuditRecordsResult {
    /// Repo-relative path of the spec examined.
    pub spec_path: String,
    /// Artifacts written, repo-relative. Empty on a converged spec.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relocated: Vec<String>,
    /// Keys where the spec block and the existing artifact disagreed, as
    /// `file:key`.
    ///
    /// The spec block wins — it is the copy every gate actually read — but the
    /// difference is **named** rather than resolved silently. Specs 031 and 041
    /// carried `should-violations: 1` in the block while their reports recorded
    /// `0`; a migration that quietly picked a side would erase the only
    /// evidence that they had drifted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disagreements: Vec<String>,
    /// Whether `spec.md` was rewritten. `false` on a converged spec, which is
    /// what makes a re-run over a partially migrated corpus safe.
    pub changed: bool,
}

/// Args for `process-waivers`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ProcessWaiversArgs {
    /// Feature directory name whose `review.md` carries the recorded `waivers`.
    /// Omitted: the project record, `{specs-root}/review.md` (spec 084).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
    /// Currently-firing findings from the review passes, one per finding, each
    /// with its `site` and `line-range`: a stored waiver covers the findings at
    /// its `(rule, file, site)` anchor, counted after collapsing those of one
    /// rule, file and site whose line ranges overlap, never across sites. On the
    /// CLI, `--fired-json FILE`.
    #[serde(default)]
    #[arg(skip)]
    pub fired: Vec<FiredFinding>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `fired` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub fired_json: Option<String>,
    /// Dimensions skipped this run (via `--security` / `--simplicity` /
    /// `--quality`). When non-empty, the run is dimension-restricted and
    /// lacks the full-review picture, so a non-firing waiver is **retained**
    /// (left untouched) rather than expired — a waiver anchored to a skipped
    /// dimension must not be pruned on the strength of a partial run. Only an
    /// unrestricted run (this list empty) expires waivers.
    #[serde(default)]
    #[arg(long = "skipped-pass")]
    pub skipped_passes: Vec<String>,
    /// The run's `--since`, when it took one, since a waiver on a file the run's
    /// scope does not hold is retained, and a run given it drops none as not
    /// belonging to the spec (spec 086). Absent, the default window's scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub since: Option<String>,
}

/// Result for `process-waivers`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ProcessWaiversResult {
    /// Where the lists are: in this result, or, past `[artifacts]
    /// read-size-bytes`, in the file `lists-file` names (spec 073,
    /// BE-PAYLOAD-001).
    #[serde(default)]
    pub form: ListsForm,
    /// Entries in `applied`, in either form.
    #[serde(default)]
    pub applied_count: usize,
    /// Entries in `expired`, in either form.
    #[serde(default)]
    pub expired_count: usize,
    /// Entries in `retained`, in either form.
    #[serde(default)]
    pub retained_count: usize,
    /// Entries in `dropped`, in either form.
    #[serde(default)]
    pub dropped_count: usize,
    /// Entries in `notices`, in either form.
    #[serde(default)]
    pub notices_count: usize,
    /// Anchors that apply this run (the file exists and one to `covers`
    /// findings fire at the site). One per `(rule, file, site)` anchor, so a
    /// waiver listing several anchors contributes one per anchor. Absent in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied: Option<Vec<WaiverRef>>,
    /// Anchors that expired this run (the file is gone, the rule no longer
    /// fires at the site, more findings fire there than the anchor covers, or
    /// the entry was recorded before sites); `write-review` drops each one on
    /// the next write, and a waiver with its last anchor, as does a departure
    /// waiver's anchor its spec's `## Applicable Rules` no longer decides. On a
    /// dimension-restricted run (see `skipped-passes`) only the last two of
    /// the four conditions and a departure waiver's anchor expire. Absent in
    /// the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expired: Option<Vec<WaiverRef>>,
    /// Anchors that did not fire and were left untouched this run: it was
    /// dimension-restricted, its scope does not hold the anchor's file, which
    /// belongs to the spec or whose ownership was not examined, or the scope
    /// could not be read. Neither applied nor expired, so `write-review` keeps them
    /// in `review.md`'s frontmatter. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retained: Option<Vec<WaiverRef>>,
    /// Anchors of a spec's record that did not fire on a run with no `skipped-passes`
    /// and no `since`, on a file still on disk that the run's scope does not hold and
    /// that does not belong to the spec: no plan entry names it and no commit
    /// attributed to the spec changed it (spec 086). The host passes them to
    /// `write-review` with the expired ones, in `expired-waivers`, and shows each
    /// one's notice. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<Vec<WaiverRef>>,
    /// Whether this run could tell which files belong to the spec, absent when no
    /// anchor reached that test (spec 086).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership: Option<OwnershipState>,
    /// Why ownership was not examined, present only then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership_reason: Option<String>,
    /// Entries in `unreadable`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unreadable_count: usize,
    /// Each file the spec's ownership walk found a commit attributed to it changed
    /// whose name is not UTF-8, by its lossy spelling, which no reader opens (spec
    /// 083, AC31): no record entry, which is text, can name one, so it decides no
    /// verdict and `ownership` stays `examined`. Sorted by the files' bytes; absent
    /// when none, and in the file form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<String>,
    /// Ordered notice lines: `waiver expired: …`, `waiver dropped: …`, `waiver
    /// retained: …`, `malformed waiver …`, and `duplicate waiver: …`, in entry
    /// order. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notices: Option<Vec<String>>,
    /// In the file form, the file holding the five lists whole, from the
    /// project root: a JSON object with `applied`, `expired`, `retained`,
    /// `dropped` and `notices`, and `unreadable` when `unreadable-count` is above
    /// zero, pretty-printed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- process-decisions -------------------------------------------------------

/// The audit record whose `decisions:` list a call reads (spec 058).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::ValueEnum,
)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionRecord {
    /// `review.md` — decisions on review observations.
    Review,
    /// `analysis.md` — decisions on analyze findings.
    Analysis,
}

/// Args for `process-decisions`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ProcessDecisionsArgs {
    /// Feature directory whose record carries the `decisions:` list. Omitted:
    /// the project's review record, `{specs-root}/review.md` (spec 084), which
    /// has no analysis record beside it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
    /// Which record to read. Required: the two lists key different findings,
    /// so there is no sensible default to fall back on.
    #[arg(long, value_enum)]
    pub record: DecisionRecord,
    /// This run's finding keys — for each finding, the stored key the host
    /// matched it to, or else its own key: `{family} — {message}` for analyze;
    /// for review, the observation's rendered line. A review's violations go in
    /// `fired-violations`; a key given here counts once per entry. On the CLI,
    /// `--fired-json FILE`.
    #[serde(default)]
    #[arg(skip)]
    pub fired: Vec<String>,
    /// The review record's MUST and SHOULD violations, one entry per finding with
    /// its `site` and `line-range`, as `process-waivers`' `fired`: each is keyed
    /// `` rule {rule-id} at {file} in `{site}` ``, a `decision-key` that is not that key being refused, and
    /// the findings at a key are counted after collapsing those of one rule, file
    /// and site whose line ranges overlap, so a stored decision with `covers`
    /// matches while no more findings than it covers fire there. Refused on the
    /// analysis record. On the CLI, `--fired-violations-json FILE`.
    #[serde(default)]
    #[arg(skip)]
    pub fired_violations: Vec<FiredViolation>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `fired` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub fired_json: Option<String>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `fired-violations` argument as the MCP tool takes it.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub fired_violations_json: Option<String>,
    /// The run did not evaluate every source — a review with a pass that did
    /// not run, or an analysis that could not read a target it meant to
    /// examine (a skipped target in the *could not be read* class) or could
    /// not resolve a registered shared constitution. A non-firing decision is
    /// then **retained** rather than expired, because its finding's source may
    /// simply not have been looked at. A target excluded by construction does
    /// not restrict: it recurs on every run, and would retain a decision
    /// forever.
    #[serde(default)]
    #[arg(long)]
    pub restricted: bool,
    /// The run's `--since`, when it took one, since on the review record a decision
    /// on a file the run's scope does not hold is retained, and a run given it drops
    /// none as not belonging to the spec (spec 086). Absent, the default window's
    /// scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub since: Option<String>,
}

/// Result for `process-decisions`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ProcessDecisionsResult {
    /// Where the lists are: in this result, or, past the read size, in the
    /// file `lists-file` names (066 scenario
    /// `process-decisions-results-have-a-bounded-size`).
    pub form: ListsForm,
    /// Entries in `matched`, in either form.
    pub matched_count: usize,
    /// Entries in `expired`, in either form.
    pub expired_count: usize,
    /// Entries in `retained`, in either form, and so in the file's
    /// `retained-notices`.
    pub retained_count: usize,
    /// Entries in `lapsed`, in either form.
    pub lapsed_count: usize,
    /// Entries in `dropped`, in either form.
    #[serde(default)]
    pub dropped_count: usize,
    /// Entries in `notices`, in either form.
    pub notices_count: usize,
    /// Stored decisions whose key fired this run, less the deferrals reported
    /// in `lapsed`. The host counts each
    /// matching finding under the stored outcome and asks nothing. Absent in
    /// the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matched: Option<Vec<DecisionRef>>,
    /// Stored decisions whose key did not fire on an unrestricted run, or, on any
    /// run, a violation's whose key more findings fire at than it covers or that was
    /// recorded before sites (spec 020's AC19). Passed to the writer as
    /// `expired-decisions`, which drops them. For a deferred decision that did not
    /// fire, this is the moment the deferred work landed. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expired: Option<Vec<DecisionRef>>,
    /// Stored decisions whose key did not fire on a restricted run, or on a
    /// file the run's scope does not hold — neither matched nor expired, so
    /// the writer keeps them and the host does nothing with them. Inline only
    /// when empty: whenever one is retained, they are in the file `lists-file`
    /// names, in either form (spec 066).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retained: Option<Vec<DecisionRef>>,
    /// Stored deferrals whose key fired although the pipeline work they name
    /// is complete — its task checked or gone, its spec `done` or gone, or a
    /// rule file (spec 076). The host passes them to the writer in
    /// `expired-decisions`, which drops them, and asks for a new disposition.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lapsed: Option<Vec<DecisionRef>>,
    /// Stored decisions of a spec's review record whose key did not fire on a run
    /// neither restricted nor given `since`, on a file still on disk that the run's
    /// scope does not hold and that does not belong to the spec: no plan entry names
    /// it and no commit attributed to the spec changed it (spec 086). The host passes
    /// them to the writer in `expired-decisions`, which drops them, and shows each
    /// one's notice. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<Vec<DecisionRef>>,
    /// Whether this run could tell which files belong to the spec, absent when no
    /// stored decision reached that test (spec 086).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership: Option<OwnershipState>,
    /// Why ownership was not examined, present only then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership_reason: Option<String>,
    /// Entries in `unreadable`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unreadable_count: usize,
    /// Each file the spec's ownership walk found a commit attributed to it changed
    /// whose name is not UTF-8, by its lossy spelling, which no reader opens (spec
    /// 083, AC31): no record entry, which is text, can name one, so it decides no
    /// verdict and `ownership` stays `examined`. Sorted by the files' bytes; absent
    /// when none, and in the file form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<String>,
    /// Ordered notice lines: `decision expired: …`, `decision dropped: …`,
    /// `deferral lapsed: …`, `deferral target unreadable: …`, `malformed
    /// decision …`, and `duplicate decision: …`, in entry order, then one `N
    /// decisions retained — …` line for each reason a decision was retained (the
    /// scope could not be read, the source was not evaluated, the file was not
    /// read, its ownership was not examined), each retained decision's own
    /// `decision retained: …` line being in the file's `retained-notices`. Absent
    /// in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notices: Option<Vec<String>>,
    /// The file holding the lists whole, from the project root, in the file
    /// form and whenever a decision is retained: a JSON object with
    /// `matched`, `expired`, `retained`, `lapsed`, `dropped`, `notices` and
    /// `retained-notices`, and `unreadable` when `unreadable-count` is above zero,
    /// pretty-printed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

/// Whether a run could tell which files belong to a spec (spec 086): its plan and the
/// whole of `HEAD`'s history were read, or not, as in a shallow clone, when
/// `ownership-reason` says why.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OwnershipState {
    /// The plan and the whole history were read.
    Examined,
    /// Something was not read, so no file was judged not to belong.
    NotExamined,
}

/// When an owed review runs (084 scenario `review-owed-on-a-done-spec`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OwedAt {
    /// The spec is not `done`, so its gate holds `done` until the review runs.
    BeforeDone,
    /// A `done` spec whose owing criteria alone make a review owed: an edit that
    /// does not reopen a `done` spec owes nothing while it is `done`, and its next
    /// reopening's review judges them (spec 084).
    NextReopening,
    /// A `done` spec owing a review for code or for a rule or rule file
    /// re-enabled since its last review (spec 025, AC23), or holding what only a
    /// review clears, which is owed whatever its status and without a reopen
    /// (spec 084).
    Now,
}

// -- compute-review-scope ----------------------------------------------------

/// Args for `compute-review-scope`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ComputeReviewScopeArgs {
    /// Feature directory name whose review scope is computed.
    #[arg(long)]
    pub feature: String,
    /// Optional diff-base override (a git ref or sha), used verbatim. It moves
    /// only the window's start, and the scope rule still applies. When omitted,
    /// the base is the default `compute-review-scope`'s description states.
    #[serde(default)]
    #[arg(long)]
    pub since: Option<String>,
}

/// Result for `compute-review-scope`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ComputeReviewScopeResult {
    /// Resolved diff-base sha: empty only when `base-source` is `none`, and
    /// `HEAD`'s while the spec's move into `in-progress` is uncommitted.
    pub diff_base: String,
    /// Where the window starts.
    pub base_source: BaseSource,
    /// The commit the scope's committed part was resolved against, `HEAD` when
    /// the call ran: the `reviewed-against` a review whose passes read this
    /// scope records, so `write-review` can refuse a commit landing after it
    /// that changed a scope path (066 scenario
    /// `a-commit-after-the-scope-was-resolved-refuses-the-write`).
    #[serde(default)]
    pub head: String,
    /// Whether a review is owed, by the rule `compute-review-scope`'s description
    /// states; the gate holds `done` while it is true.
    pub review_owed: bool,
    /// When the review `review-owed` says is owed runs, present exactly when it is
    /// true, inline in either form (084 scenario `review-owed-on-a-done-spec`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owed_at: Option<OwedAt>,
    /// Where the lists are: in this result, or, past the read size, in
    /// the file `lists-file` names (066 scenario
    /// `scope-results-have-a-bounded-size`).
    pub form: ListsForm,
    /// Entries in `scope`, in either form. The scope is empty only when this
    /// is zero: a file-form result carries no list inline.
    pub scope_count: usize,
    /// Entries in `modified-since`, in either form.
    pub modified_since_count: usize,
    /// Entries in `plan-affected`, in either form.
    pub plan_affected_count: usize,
    /// Entries in `deleted`, in either form.
    pub deleted_count: usize,
    /// Entries in `excluded`, in either form.
    pub excluded_count: usize,
    /// The paths the scope left out because the installer writes them with
    /// `update` strategy and `[pinned] files` does not list them (spec 081,
    /// AC15): a commit's path by its own tree's configuration, a path a fold
    /// brought or a first review's held file by the trees of the commits that
    /// brought or changed it, and an uncommitted path or a first review's plan
    /// entry by the working tree's. One the window changed is in `excluded`, or
    /// in `deleted` when gone; a brought path, a held file or a plan entry is in
    /// neither. Each is counted once: one those configurations leave out
    /// differently is counted here when the working tree's holds it
    /// installer-written, under an `exempt-paths` entry when the working tree's
    /// exempts it, and else as it was first met (spec 081, Edge Cases).
    pub installed_path_count: usize,
    /// Each `[[review.exempt-paths]]` entry that left such a path out, with how
    /// many (spec 081, AC16): the working tree's entries in file order, then any
    /// only a walked commit's held. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exempt_paths: Option<Vec<ExemptPathCount>>,
    /// Entries in `exempt-paths`, in either form.
    pub exempt_paths_count: usize,
    /// How many commits the window's walk examined, in either form (spec 083).
    /// Absent when there is no window to walk: an empty `diff-base`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commits_examined: Option<usize>,
    /// How many of those commits left a path they changed in the project to no
    /// spec, so a clean merge is examined and never unclaimed, and a commit every
    /// path of which a plan or its tag gives a spec is not counted (spec 083, AC17
    /// and AC27). The
    /// paths they left are in `excluded`: code no spec claims is reviewed under
    /// the project record, not in a spec's scope (spec 084). Absent with
    /// `commits-examined`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commits_unclaimed: Option<usize>,
    /// On a spec's first review, one whose record at `HEAD` names no finished
    /// run (none, or one that recorded a skipped pass or a budget stop), whether
    /// the files a commit attributed to the spec changed could be told, which
    /// then join the scope (spec 086, AC6): `examined`, or `not-examined`, as in
    /// a shallow clone, when the scope holds the plan's entries without them and
    /// `ownership-reason` says why. A later review states it too when a rule or
    /// rule file re-enabled since makes it read the spec's code (`re-enabled`,
    /// spec 025, AC23). Inline in either form, and absent on any other later
    /// review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership: Option<OwnershipState>,
    /// Why ownership was not examined, present only then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership_reason: Option<String>,
    /// Entries in `unreadable`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unreadable_count: usize,
    /// Each path the window, a fold, or a first review or a re-enable (spec 025,
    /// AC23) gives the spec that its review owes and cannot read (spec 083,
    /// AC31): one whose name is not UTF-8,
    /// by its lossy spelling, which no reader opens, and of a commit a spec
    /// directory whose name is not UTF-8 claims, one outside the spec's own
    /// directory, whose owner no reader can tell. None is in `scope`, and each
    /// keeps `review-owed` true until a review's committed record moves the
    /// window past it. Sorted by the paths' bytes; absent when none, and in the
    /// file form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<String>,
    /// Entries in `criteria-owing`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub criteria_owing_count: usize,
    /// Each acceptance criterion that keeps a review owed whatever the window
    /// holds (spec 066): unticked, or ticked with no verdict in the record
    /// for its current text, by label, or `#{index}` for one with none, in body
    /// order. Absent when none, and in the file form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub criteria_owing: Vec<String>,
    /// What the record at `HEAD` names disabled that the configuration no
    /// longer disables (spec 025, AC23), which owes a review whatever the
    /// window holds. Absent when nothing is re-enabled and every read
    /// succeeded, and in the file form, where the list file holds it whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub re_enabled: Option<ReEnabled>,
    /// The review scope, by the rule `compute-review-scope`'s description states
    /// (`ductus compute-review-scope --help`). Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<Vec<String>>,
    /// Files changed between `diff-base` and the working tree inside the
    /// project directory — committed, staged, unstaged, and untracked but not
    /// ignored — named from the project root, sorted. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified_since: Option<Vec<String>>,
    /// Every path a first cell of the plan's `## Affected Files` tables
    /// names: its first backticked span, and each later one holding no
    /// whitespace and starting with none of `-`, `/` and `§`. Absent in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_affected: Option<Vec<String>>,
    /// The `modified-since` paths a review cannot read: deleted since the diff
    /// base, so out of `scope` (066 scenario
    /// `review-scope-reads-every-cell-path-and-sets-deleted-files-apart`). A
    /// path leaving the project through a link, the link entry itself
    /// included, is in it too and is never probed. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted: Option<Vec<String>>,
    /// The `modified-since` paths the scope left out, by the rule
    /// `compute-review-scope`'s description states. `write-review`'s record lists
    /// each path alone. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub excluded: Option<Vec<String>>,
    /// In the file form, the file holding the lists whole, from the project
    /// root: a JSON object with `diff-base`, `scope`, `modified-since`,
    /// `plan-affected`, `deleted`, `excluded`, `criteria-owing` and `exempt-paths`,
    /// `unreadable` when `unreadable-count` is above zero, and `re-enabled` when
    /// the result has one, one entry per line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

/// What a spec's last review ran with disabled that is judged again since
/// (spec 025, AC23): `compute-review-scope`'s `re-enabled`, and the block every
/// `performReview` request names.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReEnabled {
    /// Each rule ID the record names disabled that a judged file defines and no
    /// entry disables now, sorted; a rule a re-enabled file defines is counted
    /// under the file instead.
    pub rules: Vec<String>,
    /// Each rule-file basename the record names disabled that the rule-file
    /// directory holds and no entry disables now, sorted.
    pub rule_files: Vec<String>,
    /// The scope entries held for the re-enable alone, sorted: the spec's code,
    /// as a first review reads it, that the scope held for nothing else. A
    /// review judges these only in the pass each re-enabled rule or file
    /// belongs to, and only against those rules. Empty on a first review,
    /// which reads every entry in every pass.
    pub paths: Vec<String>,
    /// Why what the record names disabled could not be read whole: a record
    /// from before the field whose `reviewed-against` is absent, names no
    /// commit or is not held by the repository, or whose configuration there
    /// does not parse, or a rule file that could not be read. Absent when every
    /// read succeeded (`QUAL-CLAIM-001`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl ReEnabled {
    /// Whether a rule or rule file is re-enabled, which owes a review.
    #[must_use]
    pub fn owes(&self) -> bool {
        !self.rules.is_empty() || !self.rule_files.is_empty()
    }
}

/// Where a review's window starts (spec 079, AC5; spec 084, AC7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum BaseSource {
    /// The parent of the commit the spec's reopening started at, where it last left
    /// `done` or, never `done`, first entered `in-progress`: no review run is recorded.
    Reopen,
    /// That start, because every review run recorded was passed over for not reading
    /// its scope: a skipped pass, a budget stop, or a record the gate holds that states
    /// no empty `unread` or no `reviewed-against` (spec 079, AC5).
    ReopenPastPartialReview,
    /// The commit finishing the spec's last review, whether or not the spec reopened
    /// since, or that commit's parent when it is also the commit that took the spec
    /// out of `done`.
    LastReview,
    /// The `reviewed-against` of the spec's last review, when the gate holds its record
    /// until a review runs and its passes read their scope (spec 079, AC5).
    HeldReview,
    /// A `--since` override, used verbatim.
    Since,
    /// `HEAD`, because the move into `in-progress` is not committed yet and no review
    /// run is recorded.
    UncommittedTransition,
    /// The commit that set the spec `done`, or added it as `done`: it is `done` and no
    /// review run is recorded.
    ReachedDone,
    /// Nowhere: the spec never reached `in-progress` or `done`, no review run is
    /// recorded and no `--since` was given.
    #[default]
    None,
}

/// Where a list-carrying result's lists are (066 scenario
/// `scope-results-have-a-bounded-size`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ListsForm {
    /// In the result: it fits the configured read size.
    #[default]
    Inline,
    /// In the file the result's `lists-file` names: inline, the result would
    /// pass `[artifacts] read-size-bytes`.
    File,
}

// -- start-fix-rounds (spec 078) ----------------------------------------------

/// Args for `start-fix-rounds`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct StartFixRoundsArgs {
    /// Feature directory name whose review run is starting its fix rounds.
    /// Omitted: the project's review of the code no spec claims (spec 084).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
}

/// Result for `start-fix-rounds`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct StartFixRoundsResult {
    /// Sha of the snapshot: a commit object of the whole working tree,
    /// untracked files included and ignored files excluded, that no ref
    /// points at. The base of the run's first fix round.
    pub base: String,
    /// How many files the snapshot holds, so a snapshot of nothing does not
    /// read as one of a tree.
    pub files: usize,
    /// The re-read budget: after this many re-reads that found a MUST or
    /// SHOULD, the host starts no round without the operator's decision
    /// (spec 078, AC6; the runtime's one copy of the value).
    pub budget: usize,
}

// -- brief-re-read (spec 078) -------------------------------------------------

/// Args for `brief-re-read`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct BriefReReadArgs {
    /// Feature directory name under review. Omitted: the project's review of
    /// the code no spec claims (spec 084).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
    /// The round's base: `start-fix-rounds`' `base` for the first round, the
    /// previous round's `snapshot` after it.
    #[arg(long)]
    pub base: String,
}

/// What a fix round needs (spec 078).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum RoundKind {
    /// Nothing changed since the base: no round.
    #[default]
    Empty,
    /// No changed path is left to re-read: each is an analyze subject of the
    /// feature that is not a durable contract, which `/{project}:analyze` reads
    /// again before `done` but for a criterion's tick, outside the analysis
    /// digest, was changed only by commits another spec claims (spec 079), or
    /// has a name that is not UTF-8, which no re-read can open and the review of
    /// the window holding it names (spec 083, AC31).
    Exempt,
    /// Anything else: the round needs a re-read.
    ReRead,
}

/// Result for `brief-re-read`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct BriefReReadResult {
    /// What the round needs.
    pub kind: RoundKind,
    /// Where `paths`, `exempt` and `excluded` are: in this result, or, past the
    /// read size, in the file `lists-file` names (spec 078, scenario `fix-round-results-have-a-bounded-size`).
    pub form: ListsForm,
    /// Entries in `paths`, in either form. `kind`, never an absent list, says
    /// whether the round is empty.
    pub paths_count: usize,
    /// Entries in `exempt`, in either form.
    pub exempt_count: usize,
    /// Entries in `excluded`, in either form.
    pub excluded_count: usize,
    /// Entries in `unreadable`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unreadable_count: usize,
    /// The round's changed paths whose names are not UTF-8, by their lossy
    /// spellings in the order of their bytes (spec 083, AC31): never in `paths`,
    /// since no re-read can open one, and named in the brief as not to be read.
    /// One only another review's commits changed is in `excluded`. Absent when
    /// none, and in the file form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<String>,
    /// The round's paths: files inside the project that differ between the
    /// base and a snapshot of the working tree this call takes, from the project
    /// root, sorted, without the feature's own `review.md` and the paths `exempt`
    /// and `excluded` hold. Absent in the file form; `round.toml` and the brief
    /// carry every one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paths: Option<Vec<String>>,
    /// The changed paths the round's exemption covers: an analyze subject of the
    /// feature that is no durable contract, which `/{project}:analyze` reads
    /// again. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exempt: Option<Vec<String>>,
    /// The changed paths only commits another spec claims changed, with no
    /// uncommitted edit on top on either side of the round (spec 079, AC3).
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub excluded: Option<Vec<String>>,
    /// The snapshot taken now, the next round's base: present for `exempt`
    /// and `re-read`, unless the loop is switched off.
    pub snapshot: Option<String>,
    /// The brief, from the project root: present only for a `re-read` with
    /// the loop on.
    pub brief: Option<String>,
    /// Where the re-read writes its `result.json`, from the project root:
    /// present whenever `brief` is.
    pub result: Option<String>,
    /// The `[review] re-reads-off` reason when the loop is switched off; then
    /// no snapshot is returned and no brief is written.
    pub re_reads_off: Option<String>,
    /// The rounds briefed so far in this run: the feature's round directories
    /// holding a `round.toml`, this call's included when it wrote a brief.
    /// Counted from the round directory, never by the host (spec 078, AC17).
    pub rounds: usize,
    /// How many of those rounds' re-reads found a MUST or SHOULD: a complete
    /// `result.json` holding one on a path of its round, read as
    /// `read-re-read` reads it. A re-read not finished counts as none.
    pub re_reads_with_findings: usize,
    /// Whole seconds from the run's `start-fix-rounds` call, which recorded
    /// the start in the round directory, to this call, by the runtime's own
    /// clock. Null, never zero, when `elapsed-absent-reason` says there is
    /// none.
    pub elapsed_seconds: Option<u64>,
    /// Why `elapsed-seconds` is null: no readable start in the round
    /// directory, as for rounds started before the start was recorded, or a
    /// clock reading earlier than the start. Null when `elapsed-seconds` is
    /// present.
    pub elapsed_absent_reason: Option<String>,
    /// In the file form, the file holding the lists whole, from the project
    /// root: a JSON object with `paths`, `exempt` and `excluded`, and `unreadable`
    /// when `unreadable-count` is above zero, one entry per line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- read-re-read (spec 078) --------------------------------------------------

/// Args for `read-re-read`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ReadReReadArgs {
    /// Feature directory name under review. Omitted: the project's review of
    /// the code no spec claims (spec 084).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
    /// The base the round was briefed at: the `base` passed to `brief-re-read`.
    #[arg(long)]
    pub base: String,
}

/// A re-read finding's severity: the brief's severity bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum ReReadSeverity {
    /// The round's code does what the spec forbids, fails a behavior it
    /// requires, or breaks one that held.
    #[serde(rename = "MUST")]
    Must,
    /// A sentence the round made untrue, or a test that would pass with its
    /// behavior removed.
    #[serde(rename = "SHOULD")]
    Should,
    /// A style point, or anything outside the round. A case shown only by
    /// building it is no finding at all (spec 078, AC16).
    #[serde(rename = "NOTE")]
    Note,
}

/// One prescribed replacement in a re-read's `result.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PrescribedEdit {
    /// The file, from the project root.
    pub path: String,
    /// The exact text the round left, which must occur once in the file.
    pub old: String,
    /// Its replacement.
    pub new: String,
}

/// One finding in a re-read's `result.json`. Unknown fields are refused, so a
/// misspelled `edits` cannot silently drop a prescription.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReReadFinding {
    /// The finding's severity.
    pub severity: ReReadSeverity,
    /// The file it concerns, from the project root.
    pub path: String,
    /// What is wrong, on one line.
    pub text: String,
    /// The edits the re-read prescribes for it, if any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<PrescribedEdit>,
}

/// Whether a re-read finished.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ReReadState {
    /// The file parses and says `"complete": true`: a finished re-read.
    Complete,
    /// No file, or a parsed one whose `complete` is not `true`: the re-read
    /// did not finish.
    #[default]
    Incomplete,
    /// The result file is not JSON of the result file's shape, or the round's
    /// `round.toml`, which scopes it, is missing or does not parse.
    Unparseable,
}

/// Result for `read-re-read`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReadReReadResult {
    /// Whether the re-read finished. Only `complete` is a re-read; the other
    /// two leave the round needing one.
    pub state: ReReadState,
    /// Why the state is not `complete`, naming the file or the field.
    pub problem: Option<String>,
    /// MUST findings.
    pub must: usize,
    /// SHOULD findings.
    pub should: usize,
    /// NOTE findings.
    pub notes: usize,
    /// MUST and SHOULD findings that carry no `edits`: each needs a fix the
    /// re-read did not prescribe, so a later diff check cannot close it.
    pub unprescribed: usize,
    /// Findings the re-read labelled MUST or SHOULD on a path the round did
    /// not change, counted as NOTEs by the round's own `round.toml` (spec 078,
    /// AC4); `findings` carries them as NOTEs.
    pub demoted: usize,
    /// Where `findings` is: in this result, or, past the read size, in the
    /// file `lists-file` names (spec 078, scenario `fix-round-results-have-a-bounded-size`).
    pub form: ListsForm,
    /// Entries in `findings`, in either form.
    pub findings_count: usize,
    /// Every finding, a MUST or SHOULD outside the round carried as a NOTE;
    /// empty unless `complete`. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<Vec<ReReadFinding>>,
    /// In the file form, the file holding `findings` whole, from the project
    /// root: a JSON object with `findings`, pretty-printed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-prescriptions (spec 078) ------------------------------------------

/// Args for `check-prescriptions`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckPrescriptionsArgs {
    /// Feature directory name under review. Omitted: the project's review of
    /// the code no spec claims (spec 084).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
    /// The **previous** round's base: its `round.toml` names the snapshot the
    /// edits apply to, and its `result.json` holds the edits.
    #[arg(long)]
    pub base: String,
}

/// The diff check's verdict.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PrescriptionVerdict {
    /// The round is exactly the prescribed edits: each MUST and SHOULD edit
    /// applied as written, and a file's NOTE edits applied or all declined.
    Matched,
    /// It is not: something failed, differs or was not prescribed.
    Differs,
    /// The check could not run; `problem` says why. Never a match.
    #[default]
    CouldNotRun,
}

/// A prescribed edit whose `old` text did not occur exactly once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct FailedEdit {
    /// The finding's index in `result.json`.
    pub finding: usize,
    /// The edit's index within that finding.
    pub edit: usize,
    /// The edit's file, from the project root.
    pub path: String,
    /// How often `old` occurs in the file as the previous re-read read it,
    /// once the edits listed before it for that file are applied,
    /// overlapping occurrences counted: zero, or more than one. A file the
    /// snapshot does not hold as text has none.
    pub occurrences: usize,
}

/// Result for `check-prescriptions`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckPrescriptionsResult {
    /// The verdict.
    pub verdict: PrescriptionVerdict,
    /// Why the check could not run, naming the file or the edit.
    pub problem: Option<String>,
    /// The snapshot of the working tree the round was compared with: the
    /// next round's base. Absent unless the verdict is `matched`.
    pub snapshot: Option<String>,
    /// How many prescribed files were compared.
    pub examined: usize,
    /// Where `differing`, `unprescribed` and `failed` are: in this result, or,
    /// past the read size, in the file `lists-file` names (spec 078, scenario `fix-round-results-have-a-bounded-size`).
    pub form: ListsForm,
    /// Entries in `differing`, in either form.
    pub differing_count: usize,
    /// Entries in `unprescribed`, in either form.
    pub unprescribed_count: usize,
    /// Entries in `failed`, in either form.
    pub failed_count: usize,
    /// Entries in `unreadable`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unreadable_count: usize,
    /// Files changed since the previous re-read's snapshot whose names are not
    /// UTF-8, by their lossy spellings in the order of their bytes (spec 083,
    /// AC31): no edit can name one, so none is in `unprescribed`, whose files the
    /// host opens, and none changes the verdict; the review of the window holding
    /// it names it. Absent when none, and in the file form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<String>,
    /// Prescribed files the working tree holds neither with every edit
    /// applied nor with only their MUST and SHOULD findings' edits.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub differing: Option<Vec<String>>,
    /// Files changed since the previous re-read's snapshot that no edit names,
    /// the feature's own `review.md` and what only commits another spec claims
    /// changed left out.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unprescribed: Option<Vec<String>>,
    /// For a file that matches neither text, each edit whose `old` did not
    /// occur exactly once. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<Vec<FailedEdit>>,
    /// In the file form, the file holding the three lists whole, from the
    /// project root: a JSON object with `differing`, `unprescribed` and
    /// `failed`, and `unreadable` when `unreadable-count` is above zero,
    /// pretty-printed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
    /// The previous re-read's MUST and SHOULD findings with no `edits`, which
    /// a match leaves open: the loop ends at a match only when this is zero.
    pub open: usize,
}

// -- write-review ------------------------------------------------------------

/// One review finding — the record shape a `performReview` pass returns and
/// `write-review` consumes. `rule` / `severity` / `file` / `line-range` /
/// `confidence` are the extension-point contract; the render extras
/// (`summary` / `finding` / `rule-text` / `auto-fixable` / `suggested-fix`)
/// populate the per-finding block in `review.md` and default to empty so a
/// minimal finding still deserializes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReviewFinding {
    /// Rule ID (e.g., "BE-AUTHN-001").
    pub rule: String,
    /// Severity tier. A closed set, so an unrecognized value is rejected at
    /// deserialization rather than filed as the permissive tier — this field
    /// arrives from the `performReview` extension point, and the bucketing it
    /// feeds decides `blocking`. `Default` is deliberately not derived on
    /// this struct: there is no meaningful default severity.
    pub severity: ReviewSeverity,
    /// Repo-relative file path the finding anchors to.
    pub file: String,
    /// The narrowest named unit enclosing the finding that a pass can name again
    /// on a later run — a function, a type, a key path, a heading — or
    /// `(top level)`; blank or absent when the pass names none. A waiver or
    /// deferral anchors to `(rule, file, site)`, so a finding with no site counts
    /// and `--waive` and `--defer` refuse it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// Line range within the file (e.g., "42-55" or "42"); empty means the
    /// whole file (overlaps any range with the same rule + file for dedup).
    #[serde(default)]
    pub line_range: String,
    /// Confidence tier: `high` or `low`. A `low` finding lands in the
    /// Low-confidence section regardless of severity.
    #[serde(default)]
    pub confidence: String,
    /// One-line finding summary (the `### … — <summary>` heading tail).
    #[serde(default)]
    pub summary: String,
    /// One-to-three-sentence explanation.
    #[serde(default)]
    pub finding: String,
    /// Verbatim rule text quoted from the rule file.
    #[serde(default)]
    pub rule_text: String,
    /// Whether a mechanical auto-fix exists.
    #[serde(default)]
    pub auto_fixable: bool,
    /// Suggested fix (code block or prose); omitted from the render when empty.
    #[serde(default)]
    pub suggested_fix: String,
    /// A deferral of this violation (spec 076): the work that will address
    /// it, as a target, a work item, or both. `fixed` and `waived` are refused —
    /// a violation is waived with `--waive` and fixed by removing it. A deferral
    /// that releases the violation (`.ductus/reference/review.md` §Deferrals)
    /// takes it out of this spec's counts.
    #[serde(default)]
    pub disposition: Disposition,
    /// The violation's own key, `` rule {rule-id} at {file} in `{site}` ``, or the call is
    /// refused; absent, that key is used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision_key: Option<String>,
}

/// One review **observation** — something the reviewer judged real that maps
/// to no loaded rule, so it cannot be a [`ReviewFinding`]. Observations never
/// enter the MUST / SHOULD / low-confidence counts and never affect
/// `blocking`. Each carries its disposition, which `write-review` renders
/// beside it and counts under the record's `dispositions:` map (spec 058). An
/// observation is never written to the inbox.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReviewObservation {
    /// What was observed, as one line of prose. Leading it with a category
    /// (`security` / `leak` / `convention` / `bug` / `perf` / `other`) helps a
    /// reader route it, but nothing parses it.
    pub text: String,
    /// Repo-relative path (optionally `file:line`) the observation anchors to;
    /// empty when it is not anchored to one file.
    #[serde(default)]
    pub path: String,
    /// What the run did with it. Defaults to `undispositioned`.
    #[serde(default)]
    pub disposition: Disposition,
    /// The key of a stored decision the host matched this observation to via
    /// `process-decisions`. Observation text is the reviewer's own wording, so
    /// a re-observed issue is matched by the host rather than by the text
    /// reproducing byte for byte. Absent means the observation's rendered line
    /// is its key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision_key: Option<String>,
    /// The observation shows the spec's own code breaks its contract, so it
    /// takes a gating finding's dispositions: fixed in the run, or deferred to
    /// the spec's own task with the operator's confirmation, and never waived by
    /// the rule. Unless fixed, it counts in the record's `contract-breaks`, and
    /// unless also waived or released its `path`, then required, joins the record's
    /// `open-findings` (spec 079). A deferral naming an external work item
    /// releases it only when it is also marked `real_bug`, as AC34 releases a real
    /// bug and no other gating finding (spec 079, task 55).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub contract_break: bool,
    /// The observation shows a real bug, as the constitution's §brownfield-inbox defines
    /// it (spec 079, AC34). The rule never waives it.
    /// Unless fixed, waived by a person or released, by a deferral to another spec's work
    /// still to do or one naming an external work item, its `path`, then required, joins
    /// the record's `open-findings`, which holds `done` until a review clears it. It counts
    /// in no tier.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub real_bug: bool,
}

/// Args for `write-review`. Findings cross the runtime boundary as a single
/// `findings` array (the content-ingestion convention), never as several
/// large per-section prose params.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct WriteReviewArgs {
    /// Feature directory name whose `review.md` is written. Omitted: the
    /// project record, `{specs-root}/review.md`, the review of the code no
    /// spec claims (spec 084).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
    /// Write the project record's seed and nothing else: a record no review
    /// wrote, with `last-run: null` and `reviewed-against` at `HEAD`, so the
    /// window for code no spec claims starts after the commit that adds it
    /// (spec 084). Takes no other argument, and leaves an existing project
    /// record as it is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[arg(long)]
    pub seed: bool,
    /// ISO-8601 UTC timestamp recorded as the record's `last-run`.
    /// Required unless `seed`.
    #[serde(default)]
    #[arg(long, default_value = "", hide_default_value = true)]
    pub reviewed_at: String,
    /// The head `compute-review-scope` returned for the scope the passes read
    /// (`reviewed-against`). Refused when it names no commit, when `HEAD` does
    /// not descend from it, or when a later commit changed a path in the scope,
    /// unless `diff-base` is empty. Required unless `seed`.
    #[serde(default)]
    #[arg(long, default_value = "", hide_default_value = true)]
    pub reviewed_against: String,
    /// diff-base sha from `compute-review-scope` (recorded in the report); for
    /// the project record, the commit its window starts after, never empty.
    #[serde(default)]
    #[arg(long, default_value = "", hide_default_value = true)]
    pub diff_base: String,
    /// Scenario slug, when the run was scenario-targeted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub scenario: Option<String>,
    /// When true, render the "nothing to review yet" empty-scope report.
    #[serde(default)]
    #[arg(long)]
    pub empty_scope: bool,
    /// Optional Summary override; a deterministic count line is generated when
    /// absent. When the run passes `fix-rounds`, the loop's account follows
    /// either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub summary: Option<String>,
    /// Dimensions skipped this run (via `--security` / `--simplicity` / …);
    /// echoed to `skipped-passes` and omitted from the counts.
    #[serde(default)]
    #[arg(long = "skipped-pass")]
    pub skipped_passes: Vec<String>,
    /// Pass findings as a single array (the content-ingestion convention).
    /// On the CLI, `--findings-json FILE`.
    #[serde(default)]
    #[arg(skip)]
    pub findings: Vec<ReviewFinding>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `findings` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub findings_json: Option<String>,
    /// Applied waivers from `process-waivers`; matching findings are excluded
    /// from the counts and listed under Waived findings. The `alias` reads
    /// `process-waivers`' `applied` result key directly, so the waiver set
    /// threads through the exec walker's context (which merges primitive
    /// results by their bare key) as well as the MCP/host path.
    #[serde(default, alias = "applied")]
    #[arg(skip)]
    pub applied_waivers: Vec<WaiverRef>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `applied-waivers` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub applied_waivers_json: Option<String>,
    /// Expired anchors from `process-waivers`; each one is dropped from the
    /// `waivers` list in `review.md`'s frontmatter on this write (a site
    /// anchor by its `(rule, file, site)`, a departure waiver's or pre-site
    /// path by its `(rule, file)`), and a waiver left with none with it. The `alias` reads
    /// `process-waivers`' `expired` result key (see `applied_waivers`).
    #[serde(default, alias = "expired")]
    #[arg(skip)]
    pub expired_waivers: Vec<WaiverRef>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `expired-waivers` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub expired_waivers_json: Option<String>,
    /// Each `--waive` this run takes. One `waivers:` entry is recorded per item,
    /// with one anchor per `(file, site)` its rule fires at in this run that no
    /// applied waiver holds, each covering the number of findings there, stamped
    /// from `reviewed-at` and `decided-by`, and those findings leave the counts as
    /// an applied waiver's do (spec 079). Refused when the rule fires at a
    /// finding that names no site.
    #[serde(default)]
    #[arg(skip)]
    pub new_waivers: Vec<NewWaiver>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `new-waivers` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub new_waivers_json: Option<String>,
    /// Reviewer observations that map to no loaded rule, each with its
    /// disposition. Excluded from every violation count and from `blocking`;
    /// counted under `dispositions:`. A deferred or waived observation that
    /// matches no stored decision becomes one. On the CLI,
    /// `--observations-json FILE`.
    #[serde(default)]
    #[arg(skip)]
    pub observations: Vec<ReviewObservation>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `observations` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub observations_json: Option<String>,
    /// Stored decisions `process-decisions` reported expired or lapsed;
    /// dropped from `review.md`'s `decisions:` list on this write. No alias: the exec walker
    /// never runs `process-decisions`, and `expired` already binds waivers.
    #[serde(default)]
    #[arg(skip)]
    pub expired_decisions: Vec<DecisionRef>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `expired-decisions` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub expired_decisions_json: Option<String>,
    /// Who made this run's new decisions — `git config user.email`, as
    /// `waived-by` is. Required when any observation is newly deferred or
    /// waived, or any violation newly deferred; a stored decision nobody can
    /// attribute is not auditable. On the CLI, `--decided-by-json FILE` holding a
    /// JSON string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(skip)]
    pub decided_by: Option<String>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `decided-by` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub decided_by_json: Option<String>,
    /// How many of this run's in-scope files the five passes actually read.
    ///
    /// The **numerator** of a claim whose denominator the primitive derives
    /// itself (the `scope` field on the result). `write-analysis`'s
    /// `unexamined` exists for the same reason, and it was never carried over:
    /// a record holding only finding counts cannot distinguish *examined the
    /// scope and found nothing* from *examined nothing*, and the second is
    /// what a review that skipped its passes records. Both write `0/0/0`, the
    /// same `reviewed-digest`, and `blocking: false`, so no gate, audit family
    /// or reader can tell them apart.
    ///
    /// `None` is recorded as **absent**, never as zero. An unstated claim and
    /// a stated zero are different — the same distinction §grounding draws
    /// between *could not examine* and *examined and found nothing* — and the
    /// record says which.
    ///
    /// Nothing here proves the passes ran: a caller can overstate this as
    /// easily as omit it, exactly as it can with `unexamined`. What it buys is
    /// that the claim is explicit and re-derivable rather than invisible. No
    /// check reads it — `check-review-agreement` did, and was retired with the
    /// record's second home (spec 057), so this is read at the completion gate
    /// by a person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub examined: Option<u32>,
    /// The scope entries the run's passes did not read, as
    /// `compute-review-scope` lists them (spec 081): an empty list when they
    /// read every entry. Written to the record's `unread` whenever stated, so a
    /// later review of another spec takes each entry not listed as read, and
    /// `None` writes none, since a run that stated nothing did not say it read
    /// everything. An entry the run's scope does not hold is refused. On the
    /// CLI, `--unread-json FILE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(skip)]
    pub unread: Option<Vec<String>>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `unread` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as `expired-decisions-json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub unread_json: Option<String>,
    /// The run's fix rounds, in order, one entry per round with a non-empty
    /// scope (spec 078). `write-review` derives every loop field in the record
    /// from this list and accepts no count. `None` writes none of them, since
    /// a run that stated nothing about its fixes is not one with no rounds; an
    /// empty list writes them all at zero. On the CLI, `--fix-rounds-json FILE`;
    /// a file holding `[]` is the empty list, no flag is `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(skip)]
    pub fix_rounds: Option<Vec<FixRound>>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `fix-rounds` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub fix_rounds_json: Option<String>,
    /// Marks the run's fix-round loop open in the record, as `fix-rounds-open`
    /// (spec 079, AC14). Every review-command write but the last passes it;
    /// `ductus exec`, whose walker has no loop, never passes it.
    #[serde(default)]
    #[arg(long)]
    pub loop_open: bool,
    /// The criteria step's verdicts, one per acceptance criterion the run
    /// judged (spec 066). The primitive reads the criteria from `spec.md`
    /// and records the counts, each not-met criterion, and the digest of each
    /// met one; a not-met verdict sets `blocking`. `None` records no criteria
    /// fields. A verdict addressing no criterion of the spec, or addressing one
    /// another verdict addresses, is refused. On the CLI, `--criteria-json FILE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(skip)]
    pub criteria: Option<Vec<CriterionVerdict>>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `criteria` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as `unread-json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub criteria_json: Option<String>,
}

/// What `write-review`'s `seed` did with the project record (spec 084).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum SeedOutcome {
    /// No project record existed, and the seed was written.
    Written,
    /// A project record existed, a seed or a review's, and was left as it is.
    Kept,
}

/// Result for `write-review`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WriteReviewResult {
    /// Repo-relative path of the `review.md` written, or for a seed that found
    /// a record, of the record left as it is.
    pub path: String,
    /// What a `seed` call did; absent from every other call's result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<SeedOutcome>,
    /// Repo-relative path of the spec file this run read and validated; absent
    /// for the project record, which has no spec.
    ///
    /// Read, not written: spec 057 left the record one home, so `write-review`
    /// parses `spec.md`'s frontmatter as a precondition and writes only
    /// `review.md`. The path is still reported because a caller identifying
    /// which spec the record belongs to should not have to re-derive it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec_path: Option<String>,
    /// MUST violations counted (waived findings, and those their deferral
    /// releases, excluded).
    pub must_violations: u32,
    /// SHOULD violations counted (waived findings, and those their deferral
    /// releases, excluded).
    pub should_violations: u32,
    /// Low-confidence findings counted.
    pub low_confidence: u32,
    /// Findings excluded by an applied waiver.
    pub waived: u32,
    /// Observations rendered in the report's `## Observations` section.
    pub observations: u32,
    /// How the observations were dispositioned — the map this call recorded.
    pub dispositions: Dispositions,
    /// `true` when `must-violations` exceeds zero or a criterion is judged not met.
    pub blocking: bool,
    /// Derived exit code: 1 when blocking, else 0.
    pub exit_code: i32,
    /// In-scope files the caller reported its passes read, echoed from
    /// [`WriteReviewArgs::examined`]. `None` means the run stated nothing.
    pub examined: Option<u32>,
    /// The review scope size this primitive resolved **itself** — the
    /// denominator `examined` is a claim against.
    ///
    /// Derived rather than accepted for the reason `blocking`,
    /// `reviewed-digest` and the Unexamined-governance section are: a caller
    /// that supplied it could shrink it to match whatever it read. A caller
    /// can still overstate the numerator, but it cannot hide how large the
    /// subject was.
    pub scope: u32,
    /// The count the record's `excluded` field holds: the paths the scope left
    /// out (066 scenario `a-write-result-states-what-it-wrote`).
    #[serde(default)]
    pub excluded: u32,
    /// The entries of the record's `unread`; absent when the run stated none,
    /// as the record's field is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread_count: Option<u32>,
    /// The entries of the record's `decisions:` after this write, so a stored
    /// decision the write dropped shows without reading `review.md` back.
    #[serde(default)]
    pub decisions: u32,
    /// The spec's analyze-record freshness, computed against the **working
    /// tree** at the moment this review was written (spec 047 AC12).
    ///
    /// Reported so `/{project}:review` can render its `analyze` row without a
    /// second staleness implementation. It never affects `blocking` or
    /// `exit_code`: `/{project}:review` has no authority over the `done`
    /// transition, and the row is a notice rather than a gate.
    ///
    /// The working tree is the right reference point *here* because this
    /// primitive has just written `review.md` — an analyze subject — while
    /// `HEAD` has not moved, so a committed-tree comparison would report
    /// `current` at the exact moment it stopped being true.
    pub analyze_freshness: RecordFreshness,
    /// Entries in `analyze-freshness`' `paths`, in either form; zero unless
    /// its state is `stale`.
    #[serde(default)]
    pub analyze_stale_paths_count: usize,
    /// Where `analyze-freshness`' `paths`, `malformed-departures`,
    /// `superseded-deferrals` and `departure-notices` are: in this result, or
    /// past `[artifacts] read-size-bytes` in the file `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the project
    /// root: a JSON object whose `analyze-stale-paths`, `malformed-departures`,
    /// `superseded-deferrals` and `departure-notices` keys are the lists, each
    /// present even when empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
    /// Each departure entry in the spec's `## Applicable Rules` that derived no
    /// waiver because it is malformed, or names a rule an earlier entry names, as
    /// `spec.md line N: what is wrong` (spec 073). Absent when there are none,
    /// and in the file form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub malformed_departures: Vec<String>,
    /// Entries in `malformed-departures`, in either form.
    #[serde(default)]
    pub malformed_departures_count: usize,
    /// Each stored deferral of a violation a departure entry decides, which this run did
    /// not store again and pruned from `decisions:`, as a sentence naming the finding and
    /// the entry's `spec.md` line (spec 073). Absent when there are none, and
    /// in the file form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub superseded_deferrals: Vec<String>,
    /// Entries in `superseded-deferrals`, in either form.
    #[serde(default)]
    pub superseded_deferrals_count: usize,
    /// Each place a scoped departure entry's coverage is lost, as a sentence naming the
    /// entry's `spec.md` line and its covered sites: a covered file not in the tree, or a
    /// finding of its rule in a covered file at a site the entry does not list (spec 073
    /// AC12). Absent when there are none, and in the file form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub departure_notices: Vec<String>,
    /// Entries in `departure-notices`, in either form.
    #[serde(default)]
    pub departure_notices_count: usize,
    /// The criteria the run judged, as recorded; absent when it passed none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_judged: Option<u32>,
    /// The criteria it judged met; absent when it passed none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_met: Option<u32>,
    /// The criteria it judged not met; absent when it passed none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_not_met: Option<u32>,
}

// -- write-analysis ----------------------------------------------------------

/// The tier an analyze finding was detected in. No `Default`: there is no
/// meaningful default tier (see [`AnalysisFinding::tier`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AnalysisTier {
    /// Malformed or missing required structure.
    HardFail,
    /// Holds the spec out of `done`.
    Blocking,
    /// Recorded; never gated on by itself.
    Advisory,
}

/// One analyze finding and what the run did with it (spec 058).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AnalysisFinding {
    /// The tier it was detected in. Required, with no default: the writer's
    /// refusal to store a waiver for a `hard-fail` or `blocking` finding
    /// reads it, so a default could only be the permissive tier, letting an
    /// untagged blocking finding be stored as waived.
    pub tier: AnalysisTier,
    /// The detecting family, e.g. `review-state-drift`, `grounding`.
    pub family: String,
    /// One line. With `family`, forms the stored-decision key
    /// `{family} — {message}`.
    pub message: String,
    /// The citing artifact.
    #[serde(default)]
    pub path: String,
    /// `false` for a finding fixed in the run and absent from the re-check.
    #[serde(default = "default_true")]
    pub live: bool,
    /// What the run did with it. `waived` is refused for a `hard-fail` or
    /// `blocking` finding: those already gate `done`, and a waiver would be a
    /// bypass the gate does not have. `by-rule` marks what the disposition rule
    /// decided rather than a person.
    #[serde(default)]
    pub disposition: Disposition,
    /// The key of a stored decision the host matched this finding to via
    /// `process-decisions`. A host-worded message does not reproduce byte for
    /// byte across runs, so the host matches a new finding to the stored
    /// decision describing the same issue, as `/ductus:review` does for
    /// observations (scenario `analyze-findings-match-decisions-by-host-judgment`).
    /// Absent or blank means the finding's own `{family} — {message}` is its key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision_key: Option<String>,
}

fn default_true() -> bool {
    true
}

/// Args for `write-analysis` — record that `/ductus:analyze` ran, and what it
/// found, in `specs/NNN/analysis.md`.
///
/// The narrow, always-on write that makes analyze's own run durable. Its
/// detection never mutates an artifact it audits; the confirmed fixes and
/// deferrals of the fix-and-route step, and `--fix`'s status revert, are the
/// only writes to one (spec 058). Recording that the audit happened is not
/// mutating the subject — it is the same thing `write-review` does for the
/// other gate, and the reason that gate could be enforced while this one could
/// not.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct WriteAnalysisArgs {
    /// Feature directory whose `analysis.md` records the analysis.
    #[arg(long)]
    pub feature: String,
    /// ISO-8601 UTC timestamp recorded as the record's `last-run`. Host-provided,
    /// as `write-review`'s `reviewed-at` is.
    #[arg(long)]
    pub analyzed_at: String,
    /// HEAD sha the analysis ran against (the record's `analyzed-against`).
    #[arg(long)]
    pub analyzed_against: String,
    /// Hard-fail findings this run produced.
    #[serde(default)]
    #[arg(long, default_value_t = 0)]
    pub hard_fail: u32,
    /// Blocking-tier findings this run produced.
    #[serde(default)]
    #[arg(long, default_value_t = 0)]
    pub blocking_findings: u32,
    /// Advisory-tier findings this run produced. Recorded, never gated on.
    #[serde(default)]
    #[arg(long, default_value_t = 0)]
    pub advisory: u32,
    /// Targets the run could not examine — the informational `skipped` set.
    /// Required in the record so a clean result cannot be read as a fully
    /// examined one (`QUAL-CLAIM-001`).
    ///
    /// Derived from `unexamined-by-reason` when that is supplied, so the
    /// total and its breakdown cannot disagree. Supply it directly only when
    /// no breakdown is available.
    #[serde(default)]
    #[arg(long, default_value_t = 0)]
    pub unexamined: u32,
    /// The `unexamined` set broken out over the closed reason set, as
    /// `reason=count` pairs. Repeatable on the CLI
    /// (`--unexamined-reason not-a-live-claim=81`); an array of
    /// `[reason, count]` pairs on the MCP and interpreter paths.
    ///
    /// A bare total answers *that* something was unexamined and nothing
    /// about what, and the reasons are not equivalent — an exclusion by
    /// construction and a file that could not be read both increment it.
    /// Supplying the breakdown is what makes the number actionable.
    #[serde(default)]
    #[arg(long = "unexamined-reason", value_parser = parse_reason_count)]
    pub unexamined_by_reason: Vec<(String, u32)>,
    /// Every finding the run dispositioned or left owed, each with its tier
    /// and disposition (spec 058) — both passes: findings fixed in the run
    /// (`live: false`, gone from the re-check) and the re-check's live
    /// findings. The tier counts above stay the authority on how many live
    /// findings there are; a live finding this list omits is counted as
    /// undispositioned, so an omission can never read as handled. On the CLI,
    /// `--findings-json FILE`.
    #[serde(default)]
    #[arg(skip)]
    pub findings: Vec<AnalysisFinding>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `findings` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub findings_json: Option<String>,
    /// Stored decisions `process-decisions` reported expired or lapsed;
    /// dropped from `analysis.md`'s `decisions:` list on this write.
    #[serde(default)]
    #[arg(skip)]
    pub expired_decisions: Vec<DecisionRef>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `expired-decisions` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub expired_decisions_json: Option<String>,
    /// Who made this run's new decisions — `git config user.email`. Required
    /// when any live finding is newly deferred or waived. On the CLI,
    /// `--decided-by-json FILE` holding a JSON string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(skip)]
    pub decided_by: Option<String>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `decided-by` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub decided_by_json: Option<String>,
    /// This run's newly judged fired rules, each with its verdict, keyed by
    /// rule ID (spec 082): `addressed` with a `cite` naming the design
    /// subject and heading that addresses it, or `finding` with its `tier`
    /// (required: `must` or `should`, the tier it was counted in), `at` and
    /// `message`. A rule judged and not fired has no entry. Each key must name
    /// an assessable loaded rule. An `addressed` verdict whose `cite` does not
    /// resolve is not stored: the rule is recorded among those left unjudged.
    /// On the CLI, `--rule-verdicts-json FILE`.
    #[serde(default)]
    #[arg(skip)]
    pub rule_verdicts: BTreeMap<String, RuleVerdict>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `rule-verdicts` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub rule_verdicts_json: Option<String>,
    /// Every rule the run judged, fired or not (spec 082). A loaded rule the
    /// run neither judged here nor reused from the prior record is recorded
    /// as left unjudged. Repeatable on the CLI (`--judged-rule BE-LOG-002`).
    #[serde(default)]
    #[arg(long = "judged-rule")]
    pub judged_rules: Vec<String>,
}

/// Parse a `reason=count` pair for `--unexamined-reason`.
///
/// # Errors
///
/// Returns a message when the pair has no `=`, an empty reason, or a count
/// that is not a non-negative integer — a malformed breakdown must not be
/// silently dropped into a zero, which would restore the very conflation the
/// field exists to remove.
fn parse_reason_count(raw: &str) -> Result<(String, u32), String> {
    let (reason, count) = raw
        .split_once('=')
        .ok_or_else(|| format!("expected reason=count, got '{raw}'"))?;
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(format!("empty reason in '{raw}'"));
    }
    let count: u32 = count
        .trim()
        .parse()
        .map_err(|_| format!("'{count}' is not a non-negative integer in '{raw}'"))?;
    Ok((reason.to_string(), count))
}

/// Result for `write-analysis`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WriteAnalysisResult {
    /// Repo-relative path of the spec this run read and validated.
    ///
    /// Read, not written, for the reason [`WriteReviewResult::spec_path`]
    /// gives: the record is `analysis.md`'s frontmatter since spec 057, and
    /// `spec.md` is parsed only to refuse a spec whose frontmatter does not.
    pub spec_path: String,
    /// `true` when `hard-fail` or `blocking-findings` exceeds zero — the
    /// value `check-review-gate` reads.
    pub blocking: bool,
    /// The `hard-fail` the record holds: the outstanding count, net of the live
    /// findings a deferral releases, so it can differ from the count passed (066
    /// scenario `a-write-result-states-what-it-wrote`).
    #[serde(default)]
    pub hard_fail: u32,
    /// The `blocking-findings` the record holds, net as `hard-fail` is.
    #[serde(default)]
    pub blocking_findings: u32,
    /// The `advisory` the record holds.
    #[serde(default)]
    pub advisory: u32,
    /// The `unexamined` total actually written — derived from the breakdown
    /// when one was supplied, so a caller can confirm the two agree.
    #[serde(default)]
    pub unexamined: u32,
    /// Whether an `analysis.md` record already existed and this write
    /// replaced it, as opposed to writing the spec's first. Reported so a
    /// caller can tell a re-analysis from a first one.
    pub replaced: bool,
    /// Each rule this run judged a finding although its prior verdict, over
    /// the same design subjects and rule text, was not fired or addressed
    /// (spec 082). Advisory: it holds nothing, and its finding counts in its
    /// own tier as any finding does.
    ///
    /// Absent when there are none, and past `[artifacts] read-size-bytes`
    /// absent with the list in the file `lists-file` names (`BE-PAYLOAD-001`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contradictions: Vec<RuleContradiction>,
    /// Entries in `contradictions`, in either form.
    #[serde(default)]
    pub contradictions_count: usize,
    /// Where `contradictions` is: in this result, or, past the read size, in
    /// the file `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding `contradictions` whole, from the
    /// project root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
    /// Each rule the record holds as `waived` (spec 073), MUST-tier first,
    /// then every other, each tier in rule-ID order: what the body's
    /// `## Waived rules` section lists. A waived rule is neither a finding nor
    /// a pass, so the host reports it apart from both.
    ///
    /// Absent when there are none, and past `[artifacts] read-size-bytes`
    /// absent with the list in the file `lists-file` names (`BE-PAYLOAD-001`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waived: Vec<WaivedRule>,
    /// Entries in `waived`, in either form. A figure of this result only: the
    /// record carries no count of its own.
    #[serde(default)]
    pub waived_count: usize,
    /// The `dispositions:` map actually written.
    pub dispositions: Dispositions,
}

/// One rule the record holds as `waived`, in a `write-analysis` result (spec
/// 073): the `waived` verdict's fields beside the rule's tier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WaivedRule {
    /// The rule's ID.
    pub rule: String,
    /// The rule's tier, from its Statement: an assessable rule is MUST or
    /// SHOULD.
    pub tier: FindingTier,
    /// The entry's `reason:`.
    pub reason: String,
    /// The author email of the commit that introduced the entry, or
    /// `unattributed`.
    pub decided_by: String,
    /// That commit's author time; absent when `decided-by` is `unattributed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_at: Option<String>,
    /// The entry's `cited:` text; absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cited: Option<String>,
}

/// One verdict that turned from quiet to a finding with nothing changed, in a
/// `write-analysis` result (spec 082).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RuleContradiction {
    /// The rule's ID.
    pub rule: String,
    /// The earlier verdict, `not-fired` or `addressed`.
    pub earlier: String,
    /// Where the new finding was placed, as the host passed it.
    pub at: String,
    /// The new finding's message, as the host passed it.
    pub message: String,
    /// Whether the finding also counts in its tier: `false` for one at a
    /// section unchanged since the earlier verdict, which is recorded nowhere
    /// else (AC7), `true` for one at a location naming no section (AC3).
    pub counted: bool,
}

/// Parsed spec frontmatter.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct Frontmatter {
    /// Pipeline status (e.g., "clarified", "planned", "in-progress", "done").
    pub status: String,
    /// Dependency feature names.
    #[serde(default)]
    pub dependencies: Vec<String>,
    /// Topic tags (e.g., `[format, process, pipeline]`).
    #[serde(default)]
    pub tags: Vec<String>,
    /// The upstream spec a branch-scoped spec folds back into, when the
    /// spec declares one (spec 051).
    ///
    /// Declared rather than derived: nothing in the repository can compute
    /// it, and no generator rewrites it. Its presence means the fold has
    /// not happened yet, which is outstanding work — so the pipeline view
    /// reports the spec as pending and `check-unfolded-specs` names it, and it
    /// never holds `done` (spec 051's `a-pending-fold-never-holds-done`).
    ///
    /// The named spec routinely does **not** exist in this working tree: a
    /// branch-scoped spec exists because upstream moved, so its target
    /// normally lives on the upstream branch. Absence is the expected
    /// state before a merge, never a defect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folds_into: Option<String>,
    /// The specs this one owes a change to under §cross-spec-impact
    /// (spec 050's `a-declared-cross-spec-impact-gates-done`).
    ///
    /// Hand-authored, like `folds_into` and unlike `dependencies`: whether
    /// work here implies a change there is semantic judgment, and no
    /// generator can make it. Nothing detects an impact that was never
    /// declared, and the constitution says so rather than implying a
    /// mechanism it does not have.
    ///
    /// Each entry is an obligation that blocks `in-progress → done` until
    /// the named spec links back to this one. Absent and empty are the same
    /// state — most specs affect no other spec, so absence is never a
    /// finding.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cross_spec_impact: Vec<String>,
    // No `review` or `analyze` field. Each record lives in the frontmatter of
    // the artifact that owns it — `review.md` and `analysis.md` — and is loaded
    // through `load_review_record` / `load_analyze_record` (spec 057).
    //
    // Their absence here is the point: with one home per record, nothing can
    // read a second copy, so nothing can read a *stale* second copy. That was
    // not hypothetical — 031 and 041 carried `should-violations: 1` in
    // `spec.md` while their reports recorded `0`, for weeks, because every gate
    // read exactly one of the two files.
    //
    // The open-schema rule means a residual block in an unmigrated tree still
    // deserializes harmlessly rather than failing the parse, which is why
    // `validate-frontmatter` reports it explicitly instead of relying on this
    // type to reject it.
}

/// One parsed body section.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SpecSection {
    /// Section heading.
    pub heading: String,
    /// Markdown heading level (2 for `##`, etc.).
    pub level: u8,
    /// Section body text (empty unless `include-body` was set).
    pub body: String,
}

/// One acceptance-criterion checkbox.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AcceptanceCriterion {
    /// Whether the checkbox is checked.
    pub checked: bool,
    /// Criterion text, with any `AC{n}:` label prefix retained — the label
    /// is part of the criterion as authored, and stripping it here would
    /// make the reported text differ from the file.
    pub text: String,
    /// The criterion's stable `AC{n}` label, when it carries one. `None`
    /// for a criterion the labelling pass has not reached (spec 013).
    /// Callers should prefer this over the positional index when holding a
    /// reference across edits.
    pub label: Option<String>,
}

/// One open-question entry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct OpenQuestion {
    /// Question text.
    pub text: String,
}

/// One unresolved open question carried by a scenario, tagged with the
/// scenario it came from. Distinct from [`OpenQuestion`] (the spec body's
/// own list) on purpose: the two are counted apart and never merged, though
/// a feature-targeted clarify walks both (spec 046, AC33).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ScenarioOpenQuestion {
    /// Slug of the scenario carrying the question: its file's name without
    /// the `.md` extension, whatever the extension's case.
    pub scenario: String,
    /// The scenario's file name as the shared scenario listing names it,
    /// its `.md` extension in the case it is written in, so a reader that
    /// needs the file takes it from here rather than rebuilding it from the
    /// slug (spec 046, AC33).
    #[serde(default)]
    pub file: String,
    /// Question text.
    pub text: String,
}

/// Result for `read-spec`: inline up to `[artifacts] read-size-bytes`, and
/// past it with its five lists in the file `lists-file` names (spec 080, AC7).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReadSpecResult {
    /// Parsed frontmatter. The audit records are not part of the result: a
    /// caller reads them from `review.md` and `analysis.md`, which own them
    /// (spec 057), since nothing read them here and in the file form they were
    /// what passed the read size (spec 080).
    pub frontmatter: Frontmatter,
    /// Body sections in document order. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sections: Option<Vec<SpecSection>>,
    /// Entries in `sections`, in either form.
    pub sections_count: usize,
    /// Acceptance-criteria checkboxes. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acceptance_criteria: Option<Vec<AcceptanceCriterion>>,
    /// Entries in `acceptance-criteria`, in either form.
    pub acceptance_criteria_count: usize,
    /// Open Questions list, from the spec body only. Unchanged in meaning
    /// and value by spec 046 — every existing consumer keeps its behavior.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_questions: Option<Vec<OpenQuestion>>,
    /// Entries in `open-questions`, in either form.
    pub open_questions_count: usize,
    /// Unresolved questions carried by this feature's scenarios, in shared
    /// scenario order, each tagged with its source scenario. A sibling
    /// signal to `open-questions`, never merged into it: the two answer
    /// different questions. The body's count is what `clarified` asserts and
    /// what the `draft → clarified` edge turns on; these are remaining work
    /// that gates `done`, so merging them would make a spec's status
    /// contradict its own body (spec 046).
    ///
    /// The earlier rationale here — that merging "would route a feature-level
    /// target to feature-targeted clarify, which does not read scenarios" —
    /// no longer holds: feature-targeted clarify *reports* this field as of
    /// 022's `scenario-open-question-signal`. The conclusion is unchanged;
    /// only the reason is.
    ///
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario_open_questions: Option<Vec<ScenarioOpenQuestion>>,
    /// Entries in `scenario-open-questions`, in either form.
    pub scenario_open_questions_count: usize,
    /// Slugs of scenario files that could not be read while collecting
    /// `scenario-open-questions`, with each `.md` entry of `scenarios/` that is
    /// not a regular file it can read (a dangling link, a name that is not
    /// UTF-8, named lossily) and `scenarios/` itself when it, or an entry of
    /// it, cannot be listed. Absent when none was unreadable, the
    /// ordinary case, and in the file form.
    ///
    /// Present so a caller can tell *"every scenario was examined and none
    /// carries a question"* from *"a scenario could not be examined"* — an
    /// zero `scenario-open-questions-count` alone means both. An unreadable
    /// scenario is never escalated into a `done`-blocking finding (nothing
    /// can be proven about a file that will not parse), but it is reported
    /// rather than dropped, per `QUAL-CLAIM-001` (spec 046).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario_files_unreadable: Option<Vec<String>>,
    /// Entries in `scenario-files-unreadable`, in either form.
    pub scenario_files_unreadable_count: usize,
    /// Repo-relative path to the spec file.
    pub path: String,
    /// Where the five lists are: in this result, or past the read size in
    /// the file `lists-file` names.
    pub form: ListsForm,
    /// In the file form, the file holding the five lists whole, from the
    /// project root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- read-tasks --------------------------------------------------------------

/// Args for `read-tasks`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ReadTasksArgs {
    /// Feature directory name under the spec root.
    #[arg(long)]
    pub feature: String,
}

/// One sub-item under a top-level task.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct Subtask {
    /// Sub-item text.
    pub text: String,
    /// Whether the checkbox is checked.
    pub checked: bool,
}

/// One top-level task.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct Task {
    /// Top-level task number (e.g., "1", "12").
    pub number: String,
    /// Task heading text.
    pub heading: String,
    /// Subtask list.
    pub subtasks: Vec<Subtask>,
    /// `Done when:` clause, if present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_when: Option<String>,
    /// Checked state of the done-when clause when it is authored in
    /// **checkbox form** (`- [ ] Done when: …`), which `/{project}:plan`'s
    /// task breakdown tends to produce. `None` for the canonical bold and
    /// bulletless forms, which carry no checkbox and so can never disagree
    /// with the subtask tally.
    ///
    /// The clause is never an addressable subtask (the read/mark index
    /// contract), so a `Some(false)` here is the one case where every
    /// subtask can be checked while an unchecked box is still visible in
    /// the block — the signal `/{project}:implement` reports rather than
    /// rounding up (scenario unchecked-done-when-clause-tally).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_when_checked: Option<bool>,
    /// Phase container heading text, when the task lives under a `## …`
    /// phase (e.g., `Phase A — Refactor`). `None` for flat-structure tasks
    /// declared directly at level 2 (`## N. Title`). Absent from the JSON
    /// output when `None`, so existing consumers that don't know about
    /// phased structure still parse correctly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
}

/// Result for `read-tasks`: inline up to `[artifacts] read-size-bytes`, and
/// past it with the task list in the file `lists-file` names (spec 080, AC7).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReadTasksResult {
    /// Tasks in declaration order. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tasks: Option<Vec<Task>>,
    /// Entries in `tasks`, in either form.
    pub tasks_count: usize,
    /// Repo-relative path to the tasks file.
    pub path: String,
    /// Where the task list is: in this result, or past the read size in the
    /// file `lists-file` names.
    pub form: ListsForm,
    /// In the file form, the file holding the task list whole, from the
    /// project root: a JSON object with its `tasks` key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- mark-task ---------------------------------------------------------------

/// Args for `mark-task`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct MarkTaskArgs {
    /// Feature directory name.
    #[arg(long)]
    pub feature: String,
    /// Top-level task number (e.g., "1").
    #[arg(long)]
    pub task_number: String,
    /// Subtask index within the task (0-based).
    #[arg(long)]
    pub subtask_index: usize,
    /// Desired checkbox state.
    #[arg(long)]
    pub checked: bool,
}

/// Result shape shared by `mark-task` and `mark-criterion`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckboxToggleResult {
    /// Previous checkbox state.
    pub previous: bool,
    /// New checkbox state after the write.
    pub current: bool,
    /// Repo-relative path to the file written.
    pub path: String,
}

// -- mark-criterion ----------------------------------------------------------

/// Args for `mark-criterion`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct MarkCriterionArgs {
    /// Feature directory name.
    #[arg(long)]
    pub feature: String,
    /// Acceptance criterion index (0-based, ordered as in the spec).
    /// Mutually exclusive with `label`; supply exactly one.
    #[arg(long)]
    pub criterion_index: Option<usize>,
    /// Acceptance criterion label (e.g. `AC7`), the stable identifier a
    /// criterion carries in its text. Preferred over `criterion-index`:
    /// a label survives criteria being inserted, reordered, or removed,
    /// while an index computed before such an edit silently addresses a
    /// different criterion afterwards (spec 013).
    #[arg(long)]
    pub label: Option<String>,
    /// Desired checkbox state.
    #[arg(long)]
    pub checked: bool,
}

// -- set-status --------------------------------------------------------------

/// Args for `set-status`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct SetStatusArgs {
    /// Feature directory name.
    #[arg(long)]
    pub feature: String,
    /// Expected current status on disk.
    #[arg(long)]
    pub from: String,
    /// Desired status to write.
    #[arg(long)]
    pub to: String,
}

/// Result for `set-status`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SetStatusResult {
    /// Previous status field value.
    pub previous: String,
    /// New status after the write.
    pub current: String,
    /// Repo-relative path to the spec file.
    pub path: String,
}

// -- derive-dependencies -----------------------------------------------------

/// Args for `derive-dependencies`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct DeriveDependenciesArgs {
    /// Perform the rewrite. **Off by default: the primitive reports without
    /// writing.**
    ///
    /// Read-only is the default because the subprocess interpreter binds no
    /// argument for this primitive — a step naming it in a code span is
    /// dispatched with no arguments at all. If writing were the default,
    /// every safety-net step in `/target`, `/clarify`, `/plan`, and
    /// `/implement` would silently rewrite `dependencies:` across the whole
    /// corpus. `run-generator` reaches the same guarantee by hardcoding
    /// `--dry-run` on the scripts it invokes; this is that guarantee, expressed
    /// in the argument.
    #[serde(default)]
    #[arg(long)]
    pub write: bool,
    /// Rewrite only specs staged in the git index for the pending commit,
    /// instead of every tracked spec. The cycle check still spans the full
    /// graph — a staged edge can close a cycle through an unstaged spec. For
    /// pre-commit use, so committing one spec never rewrites another.
    #[serde(default)]
    #[arg(long)]
    pub staged: bool,
}

/// Whether a count is zero: `serde`'s `skip_serializing_if` takes a function.
#[allow(clippy::trivially_copy_pass_by_ref)] // serde's `skip_serializing_if` passes a reference
fn is_zero(count: &usize) -> bool {
    *count == 0
}

/// Result for `derive-dependencies`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DeriveDependenciesResult {
    /// Whether any spec was rewritten (or, without `write`, would be).
    pub drift: bool,
    /// Repo-relative paths of the drifted specs, sorted: rewritten under
    /// `write`, and only reported without it. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<Vec<String>>,
    /// Entries in `updated`, in either form.
    pub updated_count: usize,
    /// Specs examined and found drifted but deliberately not written —
    /// the `staged` case. Neither "in sync" nor "not examined", so they are
    /// reported separately rather than folded into either. Absent in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unwritten: Option<Vec<String>>,
    /// Entries in `unwritten`, in either form.
    pub unwritten_count: usize,
    /// Count of tracked specs actually read. Excludes any listed in
    /// `absent`, so it never overstates what the run inspected.
    pub examined: u32,
    /// Untracked specs in the worktree, which are never enumerated or
    /// rewritten (spec 017), one whose path is not UTF-8 named lossily.
    /// Reported so a zero `updated-count` cannot be read as "everything is in
    /// sync" — these were not examined at all. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub untracked_skipped: Option<Vec<String>>,
    /// Entries in `untracked-skipped`, in either form.
    pub untracked_skipped_count: usize,
    /// Specs tracked in the git index but absent from the worktree — deleted
    /// without the deletion being staged. Nothing can be derived from them, so
    /// they are named rather than dropped: they are excluded from `examined`,
    /// and reporting neither would let `examined` assert a subject the run
    /// never read (`QUAL-CLAIM-001`, recorded by 022's review on 2026-08-27).
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absent: Option<Vec<String>>,
    /// Entries in `absent`, in either form.
    pub absent_count: usize,
    /// Dependency cycles in the derived graph, each listing its members
    /// sorted, the cycles themselves sorted by least member. A single-member
    /// entry is a self-link. Empty means acyclic. This is a **domain
    /// outcome**: the caller decides whether it blocks. Absent in the file
    /// form, where `cycles-count` says whether there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycles: Option<Vec<Vec<String>>>,
    /// Entries in `cycles`, in either form.
    pub cycles_count: usize,
    /// Specs whose frontmatter opens a block it never closes, so nothing could
    /// be derived from them, and tracked specs that are, or run through, a
    /// symbolic link leaving the project, or whose path is not UTF-8 (named
    /// lossily), which are never opened or rewritten (`BE-INPUT-004`). Reported rather than repaired —
    /// `validate-frontmatter` owns diagnosing a malformed block — and never an
    /// error: an unparseable spec is an unknown, not drift.
    ///
    /// The contract this completes: a zero `updated-count` means examined-and-clean
    /// only when `unparseable-count`, `unwritable-count` and `refused-count` are also zero
    /// (`QUAL-CLAIM-001`), the same pairing `check-artifacts` has with
    /// `skipped`. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unparseable: Option<Vec<String>>,
    /// Entries in `unparseable`, in either form.
    pub unparseable_count: usize,
    /// Specs whose derived `dependencies:` differs from the frontmatter's but
    /// whose rewrite would leave a block that does not parse as YAML, so it
    /// was not written: a value shape the splice's line rules do not cover, or
    /// a block that was invalid before the rewrite. A spec that links siblings
    /// and carries no `dependencies:` key is here too, since the key's place
    /// is the author's to choose. The index is stale and
    /// the primitive cannot fix it, so unlike `unparseable` this is a failure:
    /// the CLI exits non-zero, report-only and `write` alike, naming each spec
    /// on stderr, and the key is edited by hand. Absent when empty, and in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unwritable: Option<Vec<String>>,
    /// Entries in `unwritable`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unwritable_count: usize,
    /// Specs whose rewrite was derived but not written under `write` because
    /// the file changed after it was read, so another writer's change stands
    /// (`BE-TXN-002`, spec 067). Never counted in `updated` and
    /// never in sync: the derived `dependencies:` of each is still stale. The CLI
    /// exits non-zero, naming each on stderr, so a hook stops; running again
    /// reads the file as it now is. Absent when empty, and in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<Vec<String>>,
    /// Entries in `refused`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub refused_count: usize,
    /// Repo-relative spec-root directory the run enumerated (spec 040), so a
    /// caller can tell a genuinely empty corpus from a misconfigured root.
    pub specs_root: String,
    /// Whether the run actually wrote.
    pub wrote: bool,
    /// Where the lists are: in this result, or, past the read size, in the
    /// file `lists-file` names (spec 080, AC7).
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the
    /// project root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- derive-references -------------------------------------------------------

/// Args for `derive-references`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct DeriveReferencesArgs {
    /// Perform the rewrite. Off by default, for the reason recorded on
    /// `derive-dependencies`' `write`.
    #[serde(default)]
    #[arg(long)]
    pub write: bool,
    /// Write only specs staged in the git index for the pending commit,
    /// instead of every tracked spec. The enumeration still spans every
    /// tracked spec: a reference derives from the body **and** the
    /// `[services]` registry, so a service rename drifts specs nobody
    /// touched, and an untouched spec is never staged. Those land in the
    /// result's `unwritten`. For pre-commit use, so
    /// committing one spec never rewrites another.
    #[serde(default)]
    #[arg(long)]
    pub staged: bool,
}

/// A spec holding a link to a registered service whose checkout
/// `derive-references` could not read (spec 030, scenario
/// `unreachable-services-keep-their-entries`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct NotExamined {
    /// Repo-relative path of the spec.
    pub spec: String,
    /// The service's `[services]` alias.
    pub service: String,
}

/// Result for `derive-references`: inline up to `[artifacts]
/// read-size-bytes`, and past it with its lists in the file `lists-file`
/// names and their counts inline, as `derive-dependencies`' (spec 067,
/// scenario `derive-references-results-are-bounded`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DeriveReferencesResult {
    /// Whether any spec was rewritten (or, without `write`, would be).
    pub drift: bool,
    /// Repo-relative paths of the drifted specs, sorted: rewritten under
    /// `write`, and only reported without it. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<Vec<String>>,
    /// Entries in `updated`, in either form.
    pub updated_count: usize,
    /// Specs examined and found drifted but deliberately not written — the
    /// `staged` case. Neither "in sync" nor "not examined", so they are
    /// reported separately rather than folded into either. Absent in the file
    /// form.
    ///
    /// This field carries more weight here than on
    /// [`DeriveDependenciesResult::unwritten`]. A dependency derives from the
    /// spec body alone, so it can only drift when that spec is edited — which
    /// stages it. A reference derives from the body *and* the `[services]`
    /// registry, so renaming a service alias drifts every referencing spec
    /// while leaving all of them untouched, and therefore unstaged. Without
    /// this list the pre-commit hook reports such a tree in sync on every
    /// commit indefinitely.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unwritten: Option<Vec<String>>,
    /// Entries in `unwritten`, in either form.
    pub unwritten_count: usize,
    /// Count of tracked specs actually read. Every tracked spec is walked,
    /// `staged` or not — the filter applies to the write, not the walk — but
    /// specs listed in `absent` are excluded, so this never overstates what
    /// the run inspected.
    pub examined: u32,
    /// Untracked specs in the worktree, never enumerated or rewritten
    /// (spec 017), one whose path is not UTF-8 named lossily. Reported so a
    /// zero `updated-count` cannot be read as "everything is in sync". Absent
    /// in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub untracked_skipped: Option<Vec<String>>,
    /// Entries in `untracked-skipped`, in either form.
    pub untracked_skipped_count: usize,
    /// Number of services resolved from the `[services]` registry. Zero means
    /// every harvested reference records `service: null`, which is a very
    /// different state from "no references found" — an absent registry looks
    /// identical in `updated-count` alone. One that cannot be read halts the run.
    pub registered_services: u32,
    /// Specs whose frontmatter opens a block it never closes, so nothing could
    /// be derived from them, and tracked specs that are, or run through, a
    /// symbolic link leaving the project, or whose path is not UTF-8 (named
    /// lossily), which are never opened or rewritten (`BE-INPUT-004`). Reported rather than repaired —
    /// `validate-frontmatter` owns diagnosing a malformed block — and never an
    /// error: an unparseable spec is an unknown, not drift.
    ///
    /// The contract this completes: a zero `updated-count` means examined-and-clean
    /// only when `unparseable-count`, `unwritable-count` and `refused-count` are also zero
    /// (`QUAL-CLAIM-001`), the same pairing `check-artifacts` has with
    /// `skipped`, and with `not-examined-count` above zero only for what the
    /// run could read. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unparseable: Option<Vec<String>>,
    /// Entries in `unparseable`, in either form.
    pub unparseable_count: usize,
    /// Specs whose derived `references:` differs from the frontmatter's but
    /// whose rewrite would leave a block that does not parse as YAML, so it
    /// was not written: a value shape the splice's line rules do not cover, or
    /// a block that was invalid before the rewrite. The index is stale and
    /// the primitive cannot fix it, so unlike `unparseable` this is a failure:
    /// the CLI exits non-zero, report-only and `write` alike, naming each spec
    /// on stderr, and the key is edited by hand. Absent when empty, and in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unwritable: Option<Vec<String>>,
    /// Entries in `unwritable`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unwritable_count: usize,
    /// Specs whose rewrite was derived but not written under `write` because
    /// the file changed after it was read, so another writer's change stands
    /// (`BE-TXN-002`, spec 067). Never counted in `updated` and
    /// never in sync: the derived `references:` of each is still stale. The CLI
    /// exits non-zero, naming each on stderr, so a hook stops; running again
    /// reads the file as it now is. Absent when empty, and in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<Vec<String>>,
    /// Entries in `refused`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub refused_count: usize,
    /// Specs tracked in the git index but absent from the worktree — deleted
    /// without the deletion being staged. Nothing can be derived from them, so
    /// they are named rather than dropped: they are excluded from `examined`,
    /// and reporting neither would let `examined` assert a subject the run
    /// never read (`QUAL-CLAIM-001`, recorded by 022's review on 2026-08-27).
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absent: Option<Vec<String>>,
    /// Entries in `absent`, in either form.
    pub absent_count: usize,
    /// Each spec holding a link to a registered service whose checkout the
    /// run could not read, with that service, sorted by spec, then service.
    /// Its entries for that service were kept from its own `references:`
    /// block or harvested by the `spec.md`-anchored rule, never examined
    /// against the checkout (spec 030, scenario
    /// `unreachable-services-keep-their-entries`), so a clean result with a
    /// non-empty list is in sync for what the run could read, never every
    /// link examined (`QUAL-CLAIM-001`). Never a failure, since a CI runner
    /// holds no checkout. Absent when empty, and in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_examined: Option<Vec<NotExamined>>,
    /// Entries in `not-examined`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub not_examined_count: usize,
    /// Spec-root directory name the run enumerated (spec 040).
    pub specs_root: String,
    /// Whether the run actually wrote. A result read out of context cannot
    /// then be mistaken for one that changed the tree.
    pub wrote: bool,
    /// Where the lists are: in this result, or, past the read size, in the
    /// file `lists-file` names (spec 067).
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the
    /// project root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- derive-boundary ---------------------------------------------------------

/// Args for `derive-boundary`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct DeriveBoundaryArgs {
    /// Feature directory name.
    #[arg(long)]
    pub feature: String,
}

/// Result for `derive-boundary`: inline up to `[artifacts] read-size-bytes`,
/// and past it with the boundary in the file `lists-file` names (spec 080,
/// AC7).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DeriveBoundaryResult {
    /// Boundary entries (glob patterns and concrete paths). Absent in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary: Option<Vec<String>>,
    /// Entries in `boundary`, in either form.
    pub boundary_count: usize,
    /// First commit that touched the spec dir. Empty when no commit
    /// touches it yet — the boundary is then unknowable rather than
    /// broken, and `guidance` carries the next step (scenario
    /// derive-boundary-uncommitted-spec-dir).
    pub first_commit: String,
    /// Current `HEAD` sha at derivation time. Empty on an unborn HEAD
    /// (a repo with no commits at all).
    pub current_head: String,
    /// Next-step guidance, present only when the derivation found no
    /// spec history. Its presence is the machine-readable signal that
    /// `/{project}:plan`'s validation gate refuses to advance on and
    /// that `/{project}:implement` surfaces before the walk proceeds
    /// fail-closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guidance: Option<String>,
    /// Where the boundary is: in this result, or past the read size in the
    /// file `lists-file` names.
    pub form: ListsForm,
    /// In the file form, the file holding the boundary whole, from the
    /// project root: a JSON object with its `boundary` key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-stuck -------------------------------------------------------------

/// Args for `check-stuck`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckStuckArgs {
    /// Feature directory name.
    #[arg(long)]
    pub feature: String,
    /// Commit-count threshold at which the task is considered stuck.
    #[arg(long)]
    pub threshold: u32,
}

/// Result for `check-stuck`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckStuckResult {
    /// Number of commits on `tasks.md` since `since-sha`.
    pub commit_count: u32,
    /// Whether `commit-count >= threshold` and the same task is still
    /// incomplete.
    pub stuck: bool,
    /// Sha the spec's reopening started at (origin of the count); the empty
    /// string when the start cannot be placed.
    pub since_sha: String,
    /// Threshold echoed from args.
    pub threshold: u32,
    /// Why the reopening's start could not be placed, when it could not, so a
    /// `stuck: false` from there is no answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guidance: Option<String>,
}

// -- validate-frontmatter ---------------------------------------------------

/// One frontmatter validation finding.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct FrontmatterFinding {
    /// Severity tier the constitution assigns to this finding's *condition*
    /// (§text-first-artifacts, Validation Severity) — not a fixed value for
    /// the family. See `framework/commands/analyze.md` step 2 for the host's
    /// per-finding rendering rule.
    pub severity: AnalyzeSeverity,
    /// Field path that failed validation (may be empty for cross-field issues).
    pub field: String,
    /// Human-readable description.
    pub message: String,
}

/// Args for `validate-frontmatter`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ValidateFrontmatterArgs {
    /// Repo-relative path to the artifact, whose name chooses the schema row:
    /// a `.md` file under a `scenarios/` directory takes the scenario row, a
    /// `spec.md` the spec row (and its run also checks the `review.md`,
    /// `analysis.md` and every scenario beside it), a `review.md` or
    /// `analysis.md` that record's checks; any other path is refused.
    #[arg(long)]
    pub path: String,
}

/// Result for `validate-frontmatter`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ValidateFrontmatterResult {
    /// All findings collected (empty when `clean`). Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<Vec<FrontmatterFinding>>,
    /// Entries in `findings`, in either form.
    pub findings_count: usize,
    /// Whether the frontmatter is clean.
    pub clean: bool,
    /// Where `findings` is: in this result, or past the read size in the file
    /// `lists-file` names (`BE-PAYLOAD-001`; spec 067).
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding `findings` whole, from the project
    /// root: a JSON object with its key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- resolve-anchor ----------------------------------------------------------

/// Args for `resolve-anchor`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ResolveAnchorArgs {
    /// Repo-relative path to the markdown file whose `§<anchor>` references
    /// are scanned.
    #[arg(long)]
    pub path: String,
    /// Optional repo-relative path to the file supplying the
    /// `<!-- §anchor -->` markers to resolve against. Omit to resolve
    /// against markers in `path` itself (the same-file self-consistency
    /// check). Supply a different file — e.g. the constitution — to verify
    /// that a spec's cross-file `§` references still name real sections.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub markers_path: Option<String>,
}

/// One anchor reference.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AnchorReference {
    /// Anchor name (without `§` prefix).
    pub anchor: String,
    /// 1-based line of the reference.
    pub line: u32,
    /// Whether the anchor resolves: to a marker for a `markers` reference, to
    /// a heading (or, under the line rule, a marker) for a `cross-document`
    /// one, and for a `qualified` one to a heading or marker of a document
    /// its line names, a heading of the citing file, or a marker of the
    /// markers file.
    ///
    /// An `intra-document` reference is never `false`, having resolved
    /// against the citing file, and neither is one this primitive could not
    /// judge, which carries `unjudged` instead: an unjudged reference is
    /// recorded unexamined, never reported broken.
    pub resolved: bool,
    /// How the reference was classified, and therefore what `resolved` means
    /// for it: `cross-document` (it points into a shipped document whose
    /// source was read: an explicit `**§X** in` pair, judged by equality
    /// against that document's headings alone, or a `§` on a line naming
    /// exactly one such document, judged against that source's headings, the
    /// citing file's, and the markers), `qualified` (its line names another
    /// document, or it is a code span holding a path and the reference:
    /// judged against the documents named unless `unjudged` says why not),
    /// `intra-document` (the anchor
    /// names a heading in the citing file), `markers` (a claim about the
    /// markers file), or `quoted-heading` (a `§"Heading"` the check does not
    /// read: its `anchor` is the quoted text, and it carries `unjudged`).
    #[serde(default = "default_anchor_kind")]
    pub kind: String,
    /// Present when the reference was **not judged**, naming the unexamined
    /// reason it is counted under: `anchor-target-unjudgeable` (excluded by
    /// construction — every document its line names is absent from the
    /// tree, or one is a file that is not markdown, which holds no section)
    /// or `anchor-target-unreadable` (could not be read — a document it
    /// names exists and could not be read, or is a registered
    /// `[constitutions.*]` entry that did not resolve). Absent on every
    /// judged reference (spec 067 scenario
    /// `shared-constitution-references-are-judged`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unjudged: Option<String>,
    /// Present, `true`, on an unresolved reference whose next line completes
    /// it: the text from its `§` to the end of the line, a space and the next
    /// line, judged as the reference itself is, resolves. It stays unresolved
    /// (the remedy is unwrapping the line); an explicit `**§X** in` pair is
    /// never tried.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wrapped: bool,
    /// The scenario file holding the reference, repo-relative. Present only on
    /// a reference of a scenario under the spec a `ductus exec` analyze walk
    /// scanned; absent on the spec's own references and on every direct call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// The [`AnchorReference::kind`] of a claim about the markers file: the one
/// definition `resolve-anchor` stamps and the backfill below reads.
pub(crate) const KIND_MARKERS: &str = "markers";

/// Backfill for [`AnchorReference::kind`] when deserializing a result written
/// before the field existed. Every such reference was scanned against the
/// markers file, because that was the only behavior.
fn default_anchor_kind() -> String {
    KIND_MARKERS.to_string()
}

/// Result for `resolve-anchor`. Inline up to `[artifacts] read-size-bytes`,
/// and past it with `references` and `unresolved` in the file `lists-file`
/// names, their counts inline (spec 067).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ResolveAnchorResult {
    /// All anchor references found in the file. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub references: Option<Vec<AnchorReference>>,
    /// Entries in `references`, in either form.
    pub references_count: usize,
    /// Anchor names of the references that were judged and did not resolve.
    ///
    /// A `markers`, `cross-document` or judged `qualified` reference
    /// contributes. An empty list therefore means "every reference this
    /// primitive judged resolved" — never "every `§` in this file is fine":
    /// the two unjudged counts below say what it could not judge. Absent in
    /// the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unresolved: Option<Vec<String>>,
    /// Entries in `unresolved`, in either form.
    pub unresolved_count: usize,
    /// References on a line naming another document that 071's
    /// `cross-document` rule does not judge, judged against the readable
    /// documents the line names, the citing file's headings and the markers
    /// (spec 067 scenario `shared-constitution-references-are-judged`). Those
    /// it could not judge are counted again in the two counts below.
    pub qualified: u32,
    /// References resolved against a heading in the citing file rather than
    /// the markers file.
    pub intra_document: u32,
    /// References judged against a shipped document (spec 067 scenario
    /// `pointers-into-shipped-files-are-judged`), whose source the **Shared
    /// Files** manifest maps and this primitive read. An explicit `**§X** in`
    /// pair resolves only when `X` equals a heading of that document, on any
    /// line; otherwise a `§` on a line naming exactly one such document
    /// resolves against that source's headings, the citing file's, or the
    /// markers. A heading inside a fenced block or an HTML comment is not a
    /// section. Zero wherever the installer's manifest is absent, as in every
    /// adopter.
    #[serde(default)]
    pub cross_document: u32,
    /// References not judged because nothing they name holds a section this
    /// primitive can read — every document on the line absent from the tree,
    /// or one a file that is not markdown. `/{project}:analyze` records them
    /// unexamined under `anchor-target-unjudgeable`, excluded by
    /// construction.
    #[serde(default)]
    pub anchor_target_unjudgeable: u32,
    /// References not judged because a document they name exists and could
    /// not be read, or is a registered `[constitutions.*]` entry that did not
    /// resolve. `/{project}:analyze` records them unexamined under
    /// `anchor-target-unreadable`, could not be read.
    #[serde(default)]
    pub anchor_target_unreadable: u32,
    /// References of kind `quoted-heading`: a `§` followed by a quoted
    /// heading, a form this primitive does not read. Each is counted again in
    /// `anchor-target-unjudgeable`, so none reads as passing.
    #[serde(default)]
    pub quoted_heading: u32,
    /// Unresolved references carrying `wrapped`: the reference its next line
    /// completes.
    #[serde(default)]
    pub wrapped: u32,
    /// Present only in a `ductus exec` analyze walk of a spec's `spec.md`
    /// (`/{project}:analyze` step 4): the scenario files under the spec it
    /// scanned, `0` for a spec with none. A scenario that could not be read is
    /// not counted here but in `anchor-target-unreadable`. Each scenario's
    /// references carry its `path`, and its unresolved anchors are listed as
    /// `<path>: <anchor>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenarios_examined: Option<u32>,
    /// Where `references` and `unresolved` are: in this result, or past the
    /// read size in the file `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the two lists whole, from the
    /// project root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- traverse-deps -----------------------------------------------------------

/// Args for `traverse-deps`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct TraverseDepsArgs {
    /// Feature directory name.
    #[arg(long)]
    pub feature: String,
}

/// One dependency edge.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DependencyEdge {
    /// Dependency feature name.
    pub feature: String,
    /// Whether the dependency directory exists.
    pub exists: bool,
    /// Status of the dependency (empty when `exists` is false).
    #[serde(default)]
    pub status: String,
    /// Whether the dependency status is compatible with this feature.
    pub compatible: bool,
}

/// Result for `traverse-deps`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct TraverseDepsResult {
    /// All dependency edges. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependencies: Option<Vec<DependencyEdge>>,
    /// Entries in `dependencies`, in either form.
    pub dependencies_count: usize,
    /// Overall compatibility (logical AND across direct edges, plus
    /// no cycle).
    pub compatible: bool,
    /// Strongly-connected components forming cycles in the reachable dep
    /// subgraph rooted at the targeted feature. Each entry is one SCC as
    /// a list of slugs in traversal order — multi-node cycles (size ≥ 2)
    /// and self-cycles (size 1 with a self-edge) both surface here.
    /// Empty when the walked subgraph is acyclic. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycles: Option<Vec<Vec<String>>>,
    /// Entries in `cycles`, in either form.
    pub cycles_count: usize,
    /// Where the lists are: in this result, or, past the read size, in the
    /// file `lists-file` names (spec 080, AC7).
    pub form: ListsForm,
    /// In the file form, the file holding `dependencies` and `cycles` whole,
    /// from the project root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- dashboard ---------------------------------------------------------------

/// Args for `dashboard`. The primitive takes no caller-supplied inputs —
/// the repo root, the project config (`.ductus/config.toml`, committed),
/// and the session file (`.ductus/session.toml`, gitignored per-user
/// session state), each resolved with the pre-042 legacy root fallback,
/// are the only state it reads. The empty args struct preserves
/// clap-derive consistency with every other primitive.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct DashboardArgs {}

/// Per-spec entry in the dashboard payload. The fields mirror the dashboard
/// table 1:1 — `slug` / `status` / `dependencies` / `tags` / `open-question-count`
/// drive the row's identity and labels; `has-plan` / `has-tasks` /
/// `has-data-model` / `scenarios-count` populate the artifact-existence
/// columns; `blocked-by` carries the deterministically-computed list of
/// dependency slugs whose own `status` is below `clarified` (empty when
/// unblocked), and a dependency naming no spec in this corpus is listed too.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DashboardSpec {
    /// Directory basename (e.g., "022-deterministic-runtime").
    pub slug: String,
    /// Frontmatter status (one of `draft`, `clarified`, `planned`,
    /// `in-progress`, `done`).
    pub status: String,
    /// Frontmatter `dependencies` array (empty when absent).
    pub dependencies: Vec<String>,
    /// Frontmatter `tags` array (empty when absent).
    pub tags: Vec<String>,
    /// Count of unresolved questions in the spec body's `## Open Questions`
    /// section, matching `read-spec`'s open-question semantics.
    pub open_question_count: u32,
    /// `true` when `{specs-root}/{slug}/plan.md` exists on disk.
    pub has_plan: bool,
    /// `true` when `{specs-root}/{slug}/tasks.md` exists on disk.
    pub has_tasks: bool,
    /// `true` when `{specs-root}/{slug}/data-model.md` exists on disk.
    pub has_data_model: bool,
    /// Count of `*.md` files under `{specs-root}/{slug}/scenarios/` (0 when the
    /// directory is absent).
    pub scenarios_count: u32,
    /// Total unresolved questions across this spec's scenarios. Distinct
    /// from `open-question-count`, which stays spec-body-only: the two are
    /// separate signals and are never summed (spec 046).
    pub scenario_open_question_count: u32,
    /// Slugs of the scenarios carrying those questions, in shared scenario
    /// order. Empty when the count is zero. The caller renders the callout
    /// straight from this array — a table cell cannot hold scenario names.
    pub scenarios_with_questions: Vec<String>,
    /// Dependency slugs whose own `status` is below `clarified`; empty when
    /// every dependency is at `clarified` or later. A dependency naming no spec
    /// in this corpus is listed too. The caller renders the "blocked specs"
    /// callout straight from a non-empty array.
    pub blocked_by: Vec<String>,
    /// The upstream spec this one folds back into, when it declares one
    /// (spec 051). A declared fold is work that has not happened, so the
    /// view reports the spec as carrying it rather than as complete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folds_into: Option<String>,
    /// `true` when [`Self::folds_into`] names a feature absent from this
    /// spec corpus; `false` when it resolves, and `false` whenever no fold
    /// is declared.
    ///
    /// A **report**, never a verdict. A branch-scoped spec exists because
    /// upstream moved, so before the merge its target normally lives on the
    /// upstream branch — absent here is the ordinary case, and this view
    /// cannot tell which tree it is looking at. Surfacing it is what lets an
    /// operator recognize a typo they would otherwise meet as a fold-back
    /// refusal weeks later; treating it as an error would fire on the
    /// feature's normal case.
    #[serde(default)]
    pub fold_target_missing: bool,
}

/// Config review-state summary returned alongside the per-spec
/// inventory, read from the resolved config file — the newest existing of
/// `.ductus/config.toml`, `.govern/config.toml`, or the legacy root
/// `.govern.toml`, per [`crate::schema::paths`]'s `CONFIG_CHAIN`. The `present` flag
/// distinguishes "config absent" from "config present but section absent
/// / empty" so callers can drive the callout-suppression rule correctly.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DashboardConfig {
    /// `true` when the resolved config file exists.
    pub present: bool,
    /// Basenames from `[[review.disabled-rule-files]]`. Empty when the
    /// section is absent or its array is empty. Absent in `dashboard`'s file
    /// form, which moves it to the list file under `config`, as it does
    /// `unknown-keys` (spec 022); the pipeline view's model always holds
    /// it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_rule_files: Option<Vec<String>>,
    /// Entries in `disabled-rule-files`, in either form.
    pub disabled_rule_files_count: usize,
    /// Rule IDs from `[[review.disabled-rules]]`, each entry's `rule` as
    /// written, none validated, as `disabled-rule-files` reads each `file`
    /// (spec 025, AC18). Empty when the key is absent or its array is empty.
    /// Absent in `dashboard`'s file form, which moves it to the list file
    /// under `config`; the pipeline view's model always holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_rules: Option<Vec<String>>,
    /// Entries in `disabled-rules`, in either form.
    #[serde(default)]
    pub disabled_rules_count: usize,
    /// Every key in a `ductus`-owned section that no reader recognizes, as
    /// `{location} {key}` — `[rules] surface`, or
    /// `[[review.disabled-rule-files]] entry [0] approved-by` — with a key
    /// that needs quoting quoted and escaped (spec 019). Empty when there are
    /// none or the file is absent. Absent in `dashboard`'s file form, which
    /// moves it to the list file under `config` (spec 022); the pipeline
    /// view's model always holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unknown_keys: Option<Vec<String>>,
    /// Entries in `unknown-keys`, in either form.
    pub unknown_keys_count: usize,
}

/// Scenario-level detail returned when the session target names a scenario.
/// Populated so callers render the scenario header line without a separate
/// file read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DashboardScenarioDetail {
    /// Scenario frontmatter `section` field (or the legacy `spec-ref` field
    /// for pre-017 scenarios). Empty when neither is present.
    pub section: String,
    /// One-line summary of the scenario's `## Context` section (first
    /// non-blank line, trimmed). Empty when the section is absent.
    pub context_summary: String,
    /// Count of unresolved questions in the scenario body's
    /// `## Open Questions` section.
    pub open_question_count: u32,
}

/// Session-target summary returned when the session file — the newest
/// existing of `.ductus/session.toml`, `.govern/session.toml`, or the legacy
/// root `.govern.session.toml`, per [`crate::schema::paths`]'s `SESSION_CHAIN`
/// — exists and names a target. The `feature` field always names the targeted
/// feature; `scenario` is populated when a scenario is targeted;
/// `scenario-detail` is populated alongside `scenario` to spare callers an
/// extra read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DashboardSessionTarget {
    /// Targeted feature slug as recorded in the session file.
    pub feature: String,
    /// Targeted scenario slug, when one is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario: Option<String>,
    /// Scenario header detail; present when `scenario` is `Some` and the
    /// scenario file is readable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario_detail: Option<DashboardScenarioDetail>,
}

/// Result for `dashboard`: the pipeline state as data — the per-spec
/// inventory, the repo-wide `tags-union`, the config review-state summary,
/// the standing inbox, the reopenings counts and the optional session
/// target. The view `/{project}:status` shows is `render-status`'s (spec 080).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DashboardResult {
    /// The session target this process would resolve (spec 062): its own
    /// record's when it has one, else the shared default's
    /// (`.ductus/session.toml`, legacy fallbacks); `None` when there is none or
    /// its own was cleared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_target: Option<DashboardSessionTarget>,
    /// Display label of the process's session identity (spec 062); absent
    /// for an unidentified process, whose payload is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_identity: Option<String>,
    /// Where an identified process's target came from; absent when
    /// unidentified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_source: Option<SessionSource>,
    /// Session notices the process's next command will deliver — also
    /// rendered as `Notice:` lines in `render-status`'s view. The dashboard's
    /// read is a peek, so none is consumed here. Absent when empty, and in the
    /// file form, which moves it to the list file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub session_notices: Vec<SessionNotice>,
    /// In the file form, the entries `session-notices` moved to the list file;
    /// absent inline and when there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_notices_count: Option<usize>,
    /// Repo-relative session files the peek could not parse while checking
    /// for other sessions on the target's feature — also rendered as
    /// `Unreadable:` lines, so "no co-target" never hides "not checked"
    /// (spec 062, AC22). Absent when empty, and in the file form, which moves it to the
    /// list file: the expiry sweep leaves a file it cannot parse, so the list
    /// has no bound of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub session_unreadable: Vec<String>,
    /// In the file form, the entries `session-unreadable` moved to the list
    /// file; absent inline and when there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_unreadable_count: Option<usize>,
    /// Per-spec entries in directory-name order. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub specs: Option<Vec<DashboardSpec>>,
    /// Entries in `specs`, in either form.
    pub specs_count: usize,
    /// Each feature directory whose name is not UTF-8, named lossily in corpus
    /// order: it has no spelling to open, so it is in no entry of `specs` and
    /// never read (022 task 79). Also rendered as the view's `Unread specs:`
    /// line. Absent when empty, and in the file form, which moves it to the
    /// list file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub specs_unread: Vec<String>,
    /// In the file form, the entries `specs-unread` moved to the list file;
    /// absent inline and when there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub specs_unread_count: Option<usize>,
    /// Sorted, deduplicated union of every spec's `tags` array. Empty when
    /// no spec has tags. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags_union: Option<Vec<String>>,
    /// Entries in `tags-union`, in either form.
    pub tags_union_count: usize,
    /// Config review-state summary.
    pub config: DashboardConfig,
    /// The project's standing inbox — the todos a person has logged and
    /// nobody has groomed. Rendered as the view's `Inbox:` line on every run,
    /// including when the inbox is clean or absent, so examined-and-empty and
    /// not-computed never read alike (spec 058). It moved here from
    /// `write-review` and `diff-cross-spec`: once findings stopped reaching the
    /// inbox, a count of personal todos had no bearing on the spec a review or
    /// implementation run was working on.
    pub inbox_standing: InboxStanding,
    /// How many reopenings closed over the bound on review and analysis runs and
    /// how many `in-progress` specs have no unchecked task, rendered as the view's
    /// `Reopenings:` line on every run (spec 079, AC19).
    pub reopenings: ReopeningCounts,
    /// The code no review is going to read at `HEAD`, rendered as the view's
    /// `Unreviewed code:` line on every run (spec 084, AC9).
    pub unreviewed_code: UnreviewedCodeCounts,
    /// Where `specs` and `tags-union` are, with the session lists and
    /// `specs-unread` when they are non-empty: in this result, or past
    /// `[artifacts] read-size-bytes` in the file `lists-file` names (spec 080,
    /// AC7).
    pub form: ListsForm,
    /// In the file form, the file holding the moved lists whole, from the
    /// project root: a JSON object keyed by their names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- render-status -----------------------------------------------------------

/// Args for `render-status`. It takes none: `ductus exec` dispatches a step's
/// primitive with no arguments (spec 080), and the view reads only the state
/// `dashboard` reads.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct RenderStatusArgs {}

/// Result for `render-status`: the pipeline view `/{project}:status` shows on
/// the model path, without `dashboard`'s structured payload (spec 080, AC13).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RenderStatusResult {
    /// The pipeline view as one markdown fragment — the target block, the
    /// table, the summary one item per line, the cross-service references
    /// readout (each spec's `references:` index resolved internally), the
    /// specs with work left grouped by next action, and the
    /// `/{project}:target` prompt — held, with the rest of this result, to
    /// `[artifacts] read-size-bytes`. Past it the view is cut as spec 080's
    /// `data-model.md` *The pipeline view* states, and each line standing for
    /// what was cut names `lists-file`. Returned data the host may restyle,
    /// never printed by the runtime.
    pub rendered_markdown: String,
    /// The slash-command namespace the view's `/{project}:` hints name.
    pub project: String,
    /// `inline` while the whole view fits the read size, and `file` past it,
    /// when the view is cut and `lists-file` holds it whole.
    pub form: ListsForm,
    /// In the file form, the file holding the whole view, from the project
    /// root: a JSON object whose `view` is its lines, one per entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- render-help -------------------------------------------------------------

/// Args for `render-help`. It takes none: the guide is read from the installed
/// help copy, and `ductus exec` dispatches a step's primitive with no arguments.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct RenderHelpArgs {}

/// Result for `render-help`: the guide `/{project}:help` prints (spec 080,
/// scenario `help-answers-with-no-model-turn`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RenderHelpResult {
    /// The guide as markdown, read from the installed help copy, with the
    /// project's name in each command as the copy spells it.
    pub guide: String,
    /// The slash-command namespace `Host::load` resolves, which Pi's bridge
    /// names its commands from at load.
    pub project: String,
}

// -- read-section ------------------------------------------------------------

/// Args for `read-section`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ReadSectionArgs {
    /// Repo-relative path of the document.
    #[arg(long)]
    pub path: String,
    /// Each section's heading text, without the `#` marks.
    #[arg(long = "heading", required = true)]
    pub headings: Vec<String>,
}

/// One section `read-section` returns.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct Section {
    /// The heading asked for.
    pub heading: String,
    /// Its heading line up to the next heading of the same or a higher
    /// level.
    pub text: String,
}

/// Result for `read-section` (spec 080, scenario
/// `reference-reads-follow-the-cited-sections`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReadSectionResult {
    /// The document, as passed.
    pub path: String,
    /// Each heading found, with its section, in the order asked. Absent in
    /// the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sections: Option<Vec<Section>>,
    /// Entries in `sections`, in either form.
    pub sections_count: usize,
    /// Each heading asked for that the document has no heading reading.
    pub not_found: Vec<String>,
    /// Where the sections are: in this result, or past the read size in the
    /// file `lists-file` names.
    pub form: ListsForm,
    /// In the file form, the file holding the sections whole, from the
    /// project root: a JSON object with its `sections` key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-rule-ids ----------------------------------------------------------

/// Args for `check-rule-ids`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckRuleIdsArgs {
    /// Repo-relative path to the file scanned for citations.
    #[arg(long)]
    pub path: String,
    /// Repo-relative paths to rule files defining the known rule IDs.
    #[arg(long = "rule-file")]
    pub rule_files: Vec<String>,
}

/// One rule-ID citation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RuleCitation {
    /// Rule ID as cited (e.g., "SEC-AUTHN-001").
    pub rule_id: String,
    /// Whether the ID exists in any rule file.
    pub found: bool,
    /// Whether the ID is deprecated.
    pub deprecated: bool,
    /// Whether no loaded rule file defines the ID and the citing spec lists
    /// it in `retired-rules:`: a record of a removed rule, neither found nor
    /// missing (spec 067 scenario `a-record-cites-a-removed-rule`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retired: bool,
    /// Whether no file given defines the ID but the framework ships it: its
    /// rule file was never installed, as for a surface a project does not
    /// enforce. Informational, never `missing` (spec 033 scenario
    /// `an-out-of-surface-citation-resolves`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub not_installed: bool,
}

/// Result for `check-rule-ids`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckRuleIdsResult {
    /// All citations parsed from the file. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub citations: Option<Vec<RuleCitation>>,
    /// Entries in `citations`, in either form.
    pub citations_count: usize,
    /// Cited rule IDs that don't exist. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<Vec<String>>,
    /// Entries in `missing`, in either form.
    pub missing_count: usize,
    /// Cited rule IDs that exist but are deprecated. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deprecated: Option<Vec<String>>,
    /// Entries in `deprecated`, in either form.
    pub deprecated_count: usize,
    /// Cited rule IDs that no loaded rule file defines and the citing spec
    /// lists in its `retired-rules:` frontmatter, so they pass as a record of
    /// the rule's retirement. Not in `missing`; a listed ID a loaded file
    /// still defines is `found`, never here. Omitted when empty, and in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retired: Option<Vec<String>>,
    /// Entries in `retired`, in either form. Omitted at zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub retired_count: usize,
    /// Cited rule IDs no file given defines that the framework ships, read
    /// from an index of the shipped rule IDs at the runtime's version: known,
    /// not installed. Not in `missing`, and no rule text was available to
    /// judge them against, so `/{project}:analyze` records each unexamined.
    /// Omitted when empty, and in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_installed: Option<Vec<String>>,
    /// Entries in `not-installed`, in either form. Omitted at zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub not_installed_count: usize,
    /// How many rule files were read to build the known-ID set — the
    /// denominator `missing` is asserted against.
    ///
    /// Without it, *these IDs do not exist* and *I was given nothing to check
    /// against* are the same output: `known` is built by iterating the
    /// `rule-files` argument, so an empty list makes **every** citation
    /// `missing`, and `/{project}:analyze` treats `missing` as blocking. That
    /// yields blocking findings against a correct spec and invites someone to
    /// "fix" it by deleting a valid citation. The trigger is a shell trap
    /// rather than carelessness — under zsh an unquoted parameter does not
    /// word-split, so repeated flags built as a string arrive as one argument
    /// or as none at all.
    ///
    /// A zero here is the honest form of that state and is `QUAL-CLAIM-001`
    /// applied to the primitive that enforces rule citations. Every sibling
    /// reports a denominator — `resolve-constitutions`,
    /// `derive-dependencies`, `check-corpus-links` and
    /// `check-orphaned-references` all carry `examined`, as does this one.
    pub examined: usize,
    /// Where the lists are: in this result, or past the read size in the file
    /// `lists-file` names (`BE-PAYLOAD-001`; spec 067).
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the project
    /// root: a JSON object with their keys, each list present, empty or not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-departures --------------------------------------------------------

/// Args for `check-departures`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckDeparturesArgs {
    /// Feature directory name.
    #[arg(long)]
    pub feature: String,
}

/// One well-formed departure entry (spec 073).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DepartureEntry {
    /// The rule the spec departs from.
    pub rule: String,
    /// The rule's tier, from its Statement. Absent when no loaded rule file
    /// defines the rule, and for a rule whose Statement carries no tier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<FindingTier>,
    /// The entry's `reason:`, never empty.
    pub reason: String,
    /// The entry's `cited:` text. Absent when the entry has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cited: Option<String>,
    /// The author email of the commit that introduced the entry, or
    /// `unattributed`.
    pub decided_by: String,
    /// That commit's author time, RFC 3339 UTC to the second with `Z`. Absent
    /// when `decided-by` is `unattributed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_at: Option<String>,
    /// The 1-based line of the entry's `departs:` item.
    pub line: u32,
}

/// One finding of family `departure-entries`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DepartureFinding {
    /// Always `departure-entries`.
    pub family: String,
    /// `blocking` or `advisory`.
    pub tier: AnalyzeSeverity,
    /// What is wrong, naming the line.
    pub message: String,
    /// The spec the entry is in, from the project root.
    pub path: String,
}

/// An entry's rule or citation this primitive did not judge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DepartureUnexamined {
    /// `rule-not-installed`, `rule-citations-not-checked` (no rule file was
    /// loaded), `anchor-target-unjudgeable` or `anchor-target-unreadable`.
    pub reason: String,
    /// The 1-based line of the `departs:` item for a rule, of the `cited:`
    /// text for a citation.
    pub line: u32,
}

/// Result for `check-departures`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckDeparturesResult {
    /// Where `entries`, `findings` and `unexamined` are: in this result, or,
    /// past the read size, in the file `lists-file` names (BE-PAYLOAD-001).
    pub form: ListsForm,
    /// Every well-formed entry, in document order. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entries: Option<Vec<DepartureEntry>>,
    /// Entries in `entries`, in either form.
    pub entries_count: usize,
    /// Findings of family `departure-entries`. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<Vec<DepartureFinding>>,
    /// Entries in `findings`, in either form.
    pub findings_count: usize,
    /// Rules and citations not judged; never a pass. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unexamined: Option<Vec<DepartureUnexamined>>,
    /// Entries in `unexamined`, in either form.
    pub unexamined_count: usize,
    /// In the file form, the file holding the three lists whole, from the
    /// project root: a JSON object with `entries`, `findings` and
    /// `unexamined`, pretty-printed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- read-deprecation-labels -------------------------------------------------

/// Args for `read-deprecation-labels`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ReadDeprecationLabelsArgs {
    /// Repo-relative paths to the rule files whose deprecation labels are
    /// read. Repeatable; an empty list reads nothing, and `examined` says so.
    #[arg(long = "rule-file")]
    pub rule_files: Vec<String>,
}

/// A rule in whose section a label is not the first one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct LabelFollows {
    /// The rule ID whose section holds an earlier label.
    pub rule: String,
    /// The 1-based line of that earlier label.
    pub first_line: usize,
}

/// Why a label is malformed, and the fix the audit family states for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct MalformedLabel {
    /// What is wrong with the label, naming the rules it labels.
    pub reason: String,
    /// How to write it, citing the Deprecated field's form.
    pub fix: String,
}

/// One line outside a fenced block containing `**DEPRECATED`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DeprecationLabel {
    /// The rule file, as given.
    pub file: String,
    /// The 1-based line.
    pub line: usize,
    /// The rules this line labels: those whose section it is the first label
    /// in, as `check-rule-ids` reads a rule deprecated.
    pub rules: Vec<String>,
    /// The rules in whose section it follows another label.
    pub follows: Vec<LabelFollows>,
    /// The deprecating version, when the label is in the form and the version
    /// is MAJOR.MINOR.PATCH.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deprecated_in: Option<String>,
    /// The removal target, named once as `removed in MAJOR.MINOR.PATCH`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removal_target: Option<String>,
    /// Present when `rules` is non-empty and the label is not well formed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub malformed: Option<MalformedLabel>,
}

/// Result for `read-deprecation-labels`. Inline up to `[artifacts]
/// read-size-bytes`, and past it with `labels` and `unreadable` in the file
/// `lists-file` names, their counts inline (spec 067).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReadDeprecationLabelsResult {
    /// One entry per line outside a fenced block containing `**DEPRECATED`,
    /// file by file in the order given, by line. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<DeprecationLabel>>,
    /// Entries in `labels`, in either form.
    pub labels_count: usize,
    /// Rule files that could not be read (including one that is not UTF-8),
    /// never counted in `examined`. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreadable: Option<Vec<String>>,
    /// Entries in `unreadable`, in either form.
    pub unreadable_count: usize,
    /// How many rule files were read: the denominator `labels` is asserted
    /// against.
    pub examined: usize,
    /// Where `labels` and `unreadable` are: in this result, or past the read
    /// size in the file `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the two lists whole, from the
    /// project root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-promotion-coverage ------------------------------------------------

/// Args for `check-promotion-coverage`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckPromotionCoverageArgs {
    /// Repo-relative path to the rules file whose entries are counted
    /// (e.g. the project's own contributor rules document).
    #[arg(long)]
    pub rules_file: String,
    /// Level-2 heading names inside `rules-file` whose top-level bullets are
    /// rule-bearing. Repeatable, and required: which sections carry rules is a
    /// property of the project's own file, so a default would make the
    /// denominator a claim this primitive is not entitled to make. An empty
    /// set is refused with an error, on the CLI and over MCP alike.
    #[arg(long = "section")]
    pub sections: Vec<String>,
    /// Repo-relative path to the file carrying the classification table.
    /// Omitted means the project keeps no table, which is a reported state
    /// rather than a coverage of zero.
    #[arg(long)]
    pub table_file: Option<String>,
    /// Level-2 heading inside `table-file` under which the classification
    /// tables live. Every markdown table in the file is read when omitted.
    #[arg(long)]
    pub table_section: Option<String>,
    /// Substring marking an entry as a pointer at the canonical source rather
    /// than a restatement of it — in practice the constitution's repo-relative
    /// path with its anchor separator.
    #[arg(long)]
    pub pointer_link: String,
}

/// Whether a classification table was available to compare against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PromotionTableState {
    /// A table file was supplied and read.
    Read,
    /// No table file was supplied. Distinct from a table that is present and
    /// empty: a project keeping no classification table has not been
    /// examined-and-found-fully-routed, and the two must not render alike.
    NoTable,
}

/// Result for `check-promotion-coverage`.
///
/// The four terms of `unclassified = rule-bearing - (table-keyed u
/// pointer-citing)` are each reported alongside the difference, because
/// the figure has never been reproducible by hand: every recorded
/// disagreement about it resolved to a difference of **method** rather than
/// decay — counting the pointer side as whole-file lines rather than as
/// rule-bearing bullets in the named sections, and a matcher that failed to
/// strip a trailing parenthetical from a table key. Reporting only the
/// difference would hide exactly the terms those disagreements turned on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckPromotionCoverageResult {
    /// Top-level bullets across the named sections — the denominator.
    pub rule_bearing: usize,
    /// Entries matched by a classification-table key.
    pub table_keyed: usize,
    /// Entries carrying `pointer-link`.
    pub pointer_citing: usize,
    /// Size of the union of the two sets.
    pub classified: usize,
    /// `rule-bearing - classified`.
    pub unclassified: usize,
    /// The lead phrase of every entry in neither set, so the result is a
    /// worklist rather than a number.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unclassified_entries: Option<Vec<String>>,
    /// Entries in `unclassified-entries`, in either form.
    pub unclassified_entries_count: usize,
    /// Table rows read from `table-file`.
    pub table_rows: usize,
    /// Table keys matching no entry. **Load-bearing, not a diagnostic**: this
    /// is how a *reworded* entry surfaces. A lead-phrase key degrades loudly
    /// to not matching at all, where a positional identifier would have
    /// degraded silently to matching whichever entry later occupied its slot.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unmatched_keys: Option<Vec<String>>,
    /// Entries in `unmatched-keys`, in either form.
    pub unmatched_keys_count: usize,
    /// Named sections that do not occur in `rules-file`. Reported rather than
    /// contributing zero bullets: a denominator that quietly shrinks when a
    /// section is renamed moves coverage in the flattering direction, which is
    /// the failure this whole measurement exists to prevent. Absent in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing_sections: Option<Vec<String>>,
    /// Entries in `missing-sections`, in either form.
    pub missing_sections_count: usize,
    /// Whether a classification table was available.
    pub table_state: PromotionTableState,
    /// Where the three lists are: in this result, or past the read size in
    /// the file `lists-file` names (`BE-PAYLOAD-001`; spec 067).
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the project
    /// root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- run-generator -----------------------------------------------------------

/// Args for `run-generator`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct RunGeneratorArgs {
    /// Repo-relative path to the bash script.
    #[arg(long)]
    pub script: String,
}

/// Result for `run-generator`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RunGeneratorResult {
    /// Whether the script reported drift (non-zero exit treated as drift).
    pub drift: bool,
    /// Captured stdout.
    pub stdout: String,
    /// Captured stderr.
    pub stderr: String,
    /// Script's exit code.
    pub exit_code: i32,
}

// -- lint-markdown -----------------------------------------------------------

/// Args for `lint-markdown`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct LintMarkdownArgs {
    /// Repo-relative paths or globs to lint. Each must stay inside the
    /// project, and a glob's literal prefix or a named directory may hold no
    /// link that leaves it. A leading `:`, `!`, `#` or `-`, and a brace,
    /// parenthesis, `|` or backslash, are refused.
    #[arg(long = "path")]
    pub paths: Vec<String>,
    /// Whether to invoke `markdownlint-cli2` in fix mode.
    #[serde(default)]
    #[arg(long)]
    pub fix: bool,
}

/// One markdown-lint violation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct MarkdownViolation {
    /// Repo-relative file path.
    pub path: String,
    /// 1-based line.
    pub line: u32,
    /// `markdownlint` rule name (e.g., "MD013").
    pub rule: String,
    /// Description of the violation.
    pub message: String,
}

/// Result for `lint-markdown`: inline up to `[artifacts] read-size-bytes`, and
/// past it with the violations in the file `lists-file` names (spec 080, AC7).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct LintMarkdownResult {
    /// All violations. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub violations: Option<Vec<MarkdownViolation>>,
    /// Entries in `violations`, in either form.
    pub violations_count: usize,
    /// Whether the lint produced no violations and exited zero.
    pub clean: bool,
    /// `markdownlint-cli2` exit code.
    pub exit_code: i32,
    /// Where the violations are: in this result, or past the read size in
    /// the file `lists-file` names.
    pub form: ListsForm,
    /// In the file form, the file holding the violations whole, from the
    /// project root: a JSON object with its `violations` key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- apply-manifest ----------------------------------------------------------

/// One entry in an `apply-manifest` request.
///
/// `source` is a path relative to the args' `source-root`; `dest` is a
/// path relative to the args' `target-root`. Both use forward slashes;
/// the primitive normalizes to the host OS when joining.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ManifestEntry {
    /// Path under `source-root` to read.
    pub source: String,
    /// Path under `target-root` to write.
    pub dest: String,
    /// Per-entry strategy: `update` / `create` / `skip-if-conflict`.
    pub strategy: String,
    /// Substitution keys (without braces) to exclude for this entry only.
    /// Unlisted keys are substituted normally; unknown keys are no-ops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_literals: Option<Vec<String>>,
    /// Claude Code's command copies only (spec 080, AC29): after
    /// substitution, end the `## Instructions` preamble with a line loading
    /// the command's step tools, and the tools the command file or a section
    /// it cites invokes, in one `ToolSearch`, less the tools named by the
    /// `commands/target.md` the manifest installs, which load with the
    /// session, or by its installed copy when that entry is pinned.
    /// No line is written when none remain. `false` when absent.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tool_search_line: bool,
}

/// Args for `apply-manifest`.
///
/// `entries`, `pinned`, and `substitutions` are arrays and maps of objects,
/// which clap cannot express as flags — they arrive through the JSON context on
/// the MCP and interpreter paths. The CLI reaches them through the sibling
/// `--*-json` flags below, each a path to a file holding that field's value.
/// That surface exists because a State-B `/{project}` run drives the whole
/// bootstrap through the CLI (spec 048 scenario `state-b-continues-in-session`);
/// without it, `apply-manifest` would receive an empty manifest and copy
/// nothing — silently, since an empty manifest is a legal one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ApplyManifestArgs {
    /// Local path to the source tree (typically a prior `extract-archive`
    /// staging directory).
    #[arg(long)]
    pub source_root: String,
    /// Local path to the destination tree; created on demand for each entry.
    #[arg(long)]
    pub target_root: String,
    /// Per-entry manifest. Set via JSON context — not exposed as CLI flags.
    #[serde(default)]
    #[arg(skip)]
    pub entries: Vec<ManifestEntry>,
    /// Destination paths the primitive must never touch, regardless of strategy.
    /// Forward-slash form, relative to `target-root`. Set via JSON context.
    #[serde(default)]
    #[arg(skip)]
    pub pinned: Vec<String>,
    /// Substitution map applied to text files. **Keys are bare** — `project`,
    /// not `{project}`: the primitive matches each `{`..`}` token in a file by its
    /// inside, which holds no brace, so a key that carries one matches nothing.
    /// A placeholder-shaped or empty key is rejected before any file is touched. Per-entry `keep-literals`
    /// masks specific keys for individual entries, and is keyed the same way.
    /// Set via JSON context.
    #[serde(default)]
    #[arg(skip)]
    pub substitutions: std::collections::BTreeMap<String, String>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `entries` array.
    // `#[serde(skip)]` keeps it out of the MCP schema, so the tool contract
    // is unchanged and an MCP caller passing it is still rejected as unknown.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub entries_json: Option<String>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `pinned` array.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub pinned_json: Option<String>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `substitutions` map.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub substitutions_json: Option<String>,
}

/// One per-entry outcome from `apply-manifest`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ManifestEntryResult {
    /// Echo of the entry's `source` field.
    pub source: String,
    /// Echo of the entry's `dest` field.
    pub dest: String,
    /// One of `created` / `updated` / `unchanged` / `skipped-exists` /
    /// `skipped-pinned` / `source-missing`.
    pub action: String,
    /// Placeholder replacements applied to this entry, or `null` when
    /// substitution never ran for it.
    ///
    /// The distinction is the point, and it is `QUAL-CLAIM-001`: `0` means the
    /// file was read, decoded as UTF-8, and matched no placeholder — which is
    /// correct for a file that carries none and is the signature of a
    /// malformed substitution map for a file that does. `null` means the
    /// question was never asked, because the entry was pinned, skipped, its
    /// source was missing, it used `skip-if-conflict` (which never
    /// substitutes), or its bytes are not UTF-8. Collapsing the two into a
    /// bare `0` would let "examined and found nothing" and "never examined"
    /// arrive as the same value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub substitutions_applied: Option<u32>,
}

/// Result for `apply-manifest`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ApplyManifestResult {
    /// Per-entry outcomes in declaration order.
    pub entries: Vec<ManifestEntryResult>,
    /// Count of `created` actions across all entries.
    pub created: u32,
    /// Count of `updated` actions across all entries.
    pub updated: u32,
    /// Count of `unchanged` actions across all entries.
    pub unchanged: u32,
    /// Count of `skipped-exists` actions across all entries.
    pub skipped_exists: u32,
    /// Count of `skipped-pinned` actions across all entries.
    pub skipped_pinned: u32,
    /// Count of `source-missing` actions across all entries.
    pub source_missing: u32,
    /// Total placeholder replacements applied across every entry that ran
    /// substitution.
    ///
    /// Without it a malformed substitution map yields a result indistinguishable
    /// from a correct run, while every placeholder in every copied file survives
    /// literally. A malformed *key* is rejected outright, and so is a non-empty
    /// map lacking one of the four known placeholders that a source uses and its
    /// entry does not keep literal. A map incomplete in any other way cannot be,
    /// so the number a caller can sanity-check against its own expectation is
    /// in the result.
    pub substitutions_applied: u32,
    /// How many entries actually ran substitution — the denominator without
    /// which `substitutions-applied` cannot be read.
    ///
    /// Zero replacements across twenty entries that were substituted is a
    /// defect; zero across zero entries that were is a manifest of pinned and
    /// skipped files behaving correctly. One number cannot say which.
    pub entries_substituted: u32,
    /// Destinations of `update` entries found `unchanged` whose mode differs
    /// from the source's and that this run could not change — the file
    /// belongs to another user, or is flagged immutable — so each keeps its
    /// mode (spec 022, scenario `installed-files-are-not-group-writable`).
    /// Empty, and omitted, when every such mode was set or already matched.
    /// A destination that is itself a symbolic link is left alone and not
    /// listed (`reapply_source_mode`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes_kept: Vec<String>,
}

// -- enforce-manifest --------------------------------------------------------

/// Args for `enforce-manifest`.
///
/// Walks `directory`, removes files matching `glob-include` that are not
/// in `expected` and not in `pinned`, and returns the per-file outcome.
/// The primitive does not create `directory` when missing — that's
/// `apply-manifest`'s job.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct EnforceManifestArgs {
    /// Local path to the directory to enforce.
    #[arg(long)]
    pub directory: String,
    /// Files relative to `directory` that must remain (basenames for
    /// top-level, slash-delimited relative paths for recursive). Set via
    /// JSON context.
    #[serde(default)]
    #[arg(skip)]
    pub expected: Vec<String>,
    /// Files relative to `directory` that must remain regardless of
    /// `expected`. One `expected` also names is reported under `kept`; one it
    /// omits is reported under `pinned-kept`, so callers can surface the
    /// count in completion messages. Set via JSON context.
    #[serde(default)]
    #[arg(skip)]
    pub pinned: Vec<String>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `expected` array.
    // See `ApplyManifestArgs::entries_json` for why this surface exists.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub expected_json: Option<String>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `pinned` array.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub pinned_json: Option<String>,
    /// When `true`, walk subdirectories recursively. Default `false` —
    /// the bootstrap's slash-command cleanup is top-level only.
    #[serde(default)]
    #[arg(long)]
    pub recursive: bool,
    /// Glob applied to each file's basename. Default `*.md`. Files whose
    /// basename does not match the glob are left untouched (not even
    /// considered for removal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub glob_include: Option<String>,
}

/// Result for `enforce-manifest`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct EnforceManifestResult {
    /// Forward-slash relative paths of files removed during the walk.
    pub removed: Vec<String>,
    /// Forward-slash relative paths of files kept because they were in
    /// `expected`.
    pub kept: Vec<String>,
    /// Forward-slash relative paths of files kept because they were in
    /// `pinned`.
    pub pinned_kept: Vec<String>,
}

// -- merge-managed-block -----------------------------------------------------

/// Args for `merge-managed-block`.
///
/// Merges a framework-managed block into a file in a configurable marker shape.
/// `marker-style: "html-comment"` (default) wraps the block in a pair of
/// `<!-- BEGIN` and `<!-- END` comment lines naming the marker;
/// `marker-style: "line-prefix"`
/// uses a single `# {marker}` preamble line followed by the block, its
/// extent on disk found by aligning blank-line-delimited subsections
/// (so it can span interior blank lines) — matching `.gitignore` and
/// `.gitattributes` conventions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct MergeManagedBlockArgs {
    /// Local path to the file to merge into (relative paths resolve
    /// against the runtime's `repo`).
    #[arg(long)]
    pub path: String,
    /// Markdown / plain-text block the framework wants to install.
    /// Leading and trailing newlines are trimmed before the block is
    /// compared and written; the written region ends with one newline.
    #[arg(long)]
    pub block: String,
    /// Marker name used to delimit the framework-managed region.
    /// Defaults to `ductus-managed`. Multiple frameworks can coexist in
    /// the same file by using different marker names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub marker: Option<String>,
    /// One of `html-comment` (default) or `line-prefix`. The former
    /// uses `<!-- BEGIN/END {marker} -->` pairs; the latter uses a
    /// single `# {marker}` preamble line followed by the block, whose
    /// extent on disk is found by aligning its blank-line-delimited
    /// subsections with the supplied block's, so it can span interior
    /// blank lines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub marker_style: Option<String>,
}

/// Result for `merge-managed-block`: `path`, `action`, `marker` and
/// `marker-style`, and two `line-prefix`-only fields for the cross-boundary
/// dedup pass (`dedup-removed` count, `dedup-removed-lines` listing), both
/// absent for `html-comment` invocations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct MergeManagedBlockResult {
    /// Repo-relative or absolute path of the merged file.
    pub path: String,
    /// One of `created`, `inserted`, `updated`, `unchanged`.
    pub action: String,
    /// Marker name actually applied (echoes the arg's value or the default).
    pub marker: String,
    /// Marker style actually applied (echoes the arg's value or the default).
    pub marker_style: String,
    /// Count of adopter-area lines removed by the cross-boundary dedup
    /// pass. `Some(n)` only on `line-prefix` invocations; `None` for
    /// `html-comment` callsites (the dedup contract is line-list-shaped
    /// and doesn't apply to prose blocks).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dedup_removed: Option<u32>,
    /// Verbatim content of the adopter-area lines removed by the
    /// cross-boundary dedup pass, in source order. `Some(vec)` only on
    /// `line-prefix` invocations; `None` for `html-comment` callsites.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dedup_removed_lines: Option<Vec<String>>,
}

// -- merge-permissions -------------------------------------------------------

/// Args for `merge-permissions` — idempotently merge a canonical
/// permission allow/deny set into a JSON file, removing exact-match
/// duplicates from each array. The primitive is the deterministic surface
/// `/configure` calls; see spec 022's `framework-list-dedup` scenario for
/// the contract.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct MergePermissionsArgs {
    /// Repo-relative path of the JSON file to merge into (e.g.,
    /// `.claude/settings.local.json` on Claude Code).
    /// Host-supplied from the
    /// bootstrap-substituted `{cli-config-dir}/settings.local.json`
    /// template — no default, so a missing path fails loudly instead of
    /// silently writing to a Claude-shaped location on a non-Claude host.
    #[arg(long)]
    pub path: String,
    /// Canonical entries to ensure under `permissions.allow`. An entry
    /// outside Claude's canonical allow set is refused (spec 022).
    #[serde(default)]
    #[arg(long, value_delimiter = ',')]
    pub allow: Vec<String>,
    /// Canonical entries to ensure under `permissions.deny`.
    #[serde(default)]
    #[arg(long, value_delimiter = ',')]
    pub deny: Vec<String>,
    /// Formerly-canonical entries to remove from `permissions.allow`.
    ///
    /// Retirement is **allow-side only, by construction**. An over-broad
    /// entry in a deny set refuses more rather than approving more, so the
    /// same shape that is a hole in an allow entry is a stronger guard
    /// there; a primitive that could sweep both arrays would let a caller
    /// "finish the job" by narrowing the deny set into holes. Re-granting
    /// something a deny entry refuses is a deliberate operation with its
    /// own design, not a side effect of retiring a grant.
    ///
    /// Entries are removed by exact string match, so a pattern an adopter
    /// authored themselves is never touched — only what the framework
    /// itself once shipped and has since retired.
    ///
    /// An entry appearing in both `allow` and `revoke` is rejected
    /// (the `ConflictingRevoke` error) rather
    /// than resolved by pass order: the canonical-presence pass would
    /// re-add whatever the revoke pass removed, so the merge would never
    /// reach a fixed point and `unchanged` would never be emitted.
    #[serde(default)]
    #[arg(long, value_delimiter = ',')]
    pub revoke: Vec<String>,
    /// Merge Claude's canonical allow, deny and retired sets, which the
    /// runtime holds, beside any entries passed above, and ensure
    /// `permissions.additionalDirectories` holds the spec root and
    /// `{config-dir}/commands/{project}`, `{config-dir}` being the directory
    /// holding the file `path` names, as absolute paths (spec 080). False
    /// when absent, so a call names its entries.
    #[serde(default)]
    #[arg(long)]
    pub canonical: bool,
}

/// Result for `merge-permissions`. Reports the action taken plus
/// per-array counts of entries added (canonical members that were
/// not present) vs. duplicates removed (exact-match entries that
/// were redundant).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct MergePermissionsResult {
    /// Repo-relative or absolute path of the merged file.
    pub path: String,
    /// One of `created`, `updated`, `unchanged`.
    pub action: String,
    /// Count of canonical `allow` entries appended (not already present).
    pub allow_added: u32,
    /// Count of duplicate `allow` entries removed.
    pub allow_deduped: u32,
    /// Count of retired `allow` entries removed — every copy of a
    /// `revoke` member that was present. A doubled retired entry counts
    /// twice here and not at all under `allow-deduped`: the retirement
    /// is why both copies went, so attributing one of them to dedup
    /// would credit that pass with work it did not do.
    pub allow_revoked: u32,
    /// The distinct retired entries the revoke pass removed, in the order
    /// `revoke` (or, under `canonical`, the retired set) lists them.
    pub revoked: Vec<String>,
    /// Count of canonical `deny` entries appended (not already present).
    pub deny_added: u32,
    /// Count of duplicate `deny` entries removed.
    pub deny_deduped: u32,
    /// The paths appended to `permissions.additionalDirectories`, in order;
    /// empty unless the call was canonical.
    pub directories_added: Vec<String>,
}

// -- merge-status-hook -------------------------------------------------------

/// Args for `merge-status-hook` — install Claude Code's `UserPromptExpansion`
/// hooks for `/{project}:status` and `/{project}:help` into a settings file
/// (spec 080).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct MergeStatusHookArgs {
    /// Repo-relative path of the settings file, the bootstrap-substituted
    /// `{cli-config-dir}/settings.local.json`. No default, as for
    /// `merge-permissions`.
    #[arg(long)]
    pub path: String,
}

/// Result for `merge-status-hook`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct MergeStatusHookResult {
    /// One of `created` (no file existed), `updated` (either entry was added),
    /// `unchanged` (both were already there), or `skipped` (nothing written).
    pub action: String,
    /// The version `claude --version` reported, null when it was unreadable.
    pub claude_version: Option<String>,
    /// Why the entries were skipped: a version older than 2.1.101, or one
    /// that could not be read. Null unless `action` is `skipped`.
    pub reason: Option<String>,
}

// -- extract-archive ---------------------------------------------------------

/// Args for `extract-archive`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ExtractArchiveArgs {
    /// Absolute path to the archive (`.tar.gz`, `.tgz`, `.zip`), inside the
    /// system temp directory.
    #[arg(long)]
    pub archive: String,
    /// Destination directory, an absolute path inside the system temp
    /// directory; created if missing.
    #[arg(long)]
    pub dest: String,
    /// Explicit format override (`tar-gz` / `zip`). Auto-detected from the
    /// archive's extension when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub format: Option<String>,
}

/// Result for `extract-archive`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ExtractArchiveResult {
    /// Absolute path of the destination directory, inside the system temp
    /// directory, as `dest` was validated.
    pub dest: String,
    /// Paths of every regular file extracted, relative to `dest`, in archive
    /// order.
    pub files: Vec<String>,
    /// Count of regular files extracted (directories are not counted).
    pub count: u32,
    /// Detected or override format echoed back (`tar-gz` or `zip`).
    pub format: String,
}

// -- fetch-archive -----------------------------------------------------------

/// Args for `fetch-archive`.
///
/// The local destination uses the `archive` field name (not `dest`) so
/// it shares a context key with [`ExtractArchiveArgs::archive`] when both
/// primitives appear in the same procedure walk — fetch writes the
/// downloaded archive to that path; extract then reads it from the same
/// path without the host having to thread two keys.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct FetchArchiveArgs {
    /// URL of the archive (`.tar.gz`, `.zip`, etc.).
    #[arg(long)]
    pub url: String,
    /// URL of the sha256 sidecar file (matching the `shasum -a 256` format —
    /// one or more lines of `<hex>  <filename>`). **Optional**: when
    /// absent the primitive downloads without verifying but still
    /// returns the computed sha256 in the result, so callers can verify
    /// out-of-band against a known-good digest if desired.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub sha256_url: Option<String>,
    /// Absolute path inside the system temp directory where the downloaded
    /// archive is written (`/ductus` passes one under its `{tempdir}`). Used
    /// as the `archive` input by a subsequent `extract-archive` step in the
    /// bootstrap procedure.
    #[arg(long)]
    pub archive: String,
}

/// Result for `fetch-archive`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct FetchArchiveResult {
    /// Absolute path inside the system temp directory where the archive was
    /// written, as `archive` was validated.
    pub path: String,
    /// Lowercase hex sha256 of the downloaded archive. When the args
    /// included `sha256_url`, this value also matched the sidecar's
    /// digest (verification succeeded). When the sidecar URL was
    /// absent, this is the computed digest only — the host can
    /// compare it against a known-good value out-of-band.
    pub sha256: String,
    /// Whether the sha256 was verified against a sidecar URL provided
    /// in the args. `false` when no sidecar URL was supplied.
    pub verified: bool,
    /// Size of the downloaded archive in bytes.
    pub bytes: u64,
}

// -- gate-confirm ------------------------------------------------------------

/// Args for `gate-confirm`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct GateConfirmArgs {
    /// Named gate (e.g., "plan-finalize-status").
    #[arg(long)]
    pub gate: String,
    /// Prompt shown to the user.
    #[arg(long)]
    pub prompt: String,
}

/// Result for `gate-confirm`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct GateConfirmResult {
    /// Whether the user confirmed.
    pub confirmed: bool,
}

// -- create-scenario ---------------------------------------------------------

/// Args for `create-scenario`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CreateScenarioArgs {
    /// Repo-relative feature directory (e.g., `specs/042-foo`).
    #[arg(long)]
    pub feature_path: String,
    /// Scenario slug (no extension; the filename becomes `{slug}.md`).
    #[arg(long)]
    pub slug: String,
    /// Parent-spec section name written into the scenario frontmatter.
    #[arg(long)]
    pub section: String,
    /// Assembled scenario body — the `## Context` … `## Edge Cases` markdown
    /// the LLM authored, crossing the runtime boundary as one payload (the
    /// content-ingestion convention). The primitive frames it with the
    /// `section:` frontmatter, the H1-from-slug, and the auto-appended
    /// Open / Resolved Questions scaffolding.
    #[arg(long)]
    pub body: String,
}

/// Result for `create-scenario`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CreateScenarioResult {
    /// Repo-relative path of the newly-created scenario file.
    pub created: String,
}

// -- label-criteria ----------------------------------------------------------

/// Args for `label-criteria`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct LabelCriteriaArgs {
    /// Feature directory name under the configured spec root.
    #[arg(long)]
    pub feature: String,
}

/// One `AC{n}` label the pass assigned.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct LabelAssignment {
    /// The assigned label (e.g., `AC7`).
    pub label: String,
    /// 0-based index of the criterion in body order — the same index
    /// `read-spec` lists it at and `mark-criterion` addresses it by.
    pub criterion_index: usize,
}

/// Result for `label-criteria`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct LabelCriteriaResult {
    /// Labels assigned by this run, in body order. Empty when every
    /// criterion was already labelled. Absent in the file form, which moves
    /// it to the list file, since it grows with a spec's unlabelled
    /// criteria (BE-PAYLOAD-001, spec 022).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assigned: Option<Vec<LabelAssignment>>,
    /// Entries in `assigned`, in either form.
    pub assigned_count: usize,
    /// The counter written to frontmatter — the label the next criterion
    /// will receive. Always greater than every label present in the body.
    pub next_criterion: u32,
    /// Repo-relative path of the spec examined.
    pub path: String,
    /// Whether the file was written. `false` distinguishes "already fully
    /// labelled" from "labelled just now", so a caller can report the
    /// no-op rather than an assignment it did not make.
    pub changed: bool,
    /// Where `assigned` is: in this result, or past the read size in the
    /// file `lists-file` names.
    pub form: ListsForm,
    /// In the file form, the file holding `assigned` whole, from the project
    /// root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- append-task -------------------------------------------------------------

/// Args for `append-task`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct AppendTaskArgs {
    /// Repo-relative feature directory (e.g., `specs/042-foo`).
    #[arg(long)]
    pub feature_path: String,
    /// Task title (the text after the `## N. ` heading prefix).
    #[arg(long)]
    pub title: String,
    /// Body content for the task's `Done when:` clause.
    #[arg(long)]
    pub done_when: String,
    /// Optional checkbox sub-items to render inside the task block. Pass the
    /// item *content* only — the primitive renders the `- [ ] ` marker, and a
    /// caller-supplied leading marker (`- `, `- [ ] `, `- [x] `) is stripped
    /// so it cannot double. When omitted, the primitive emits a single default
    /// `- [ ] Implement the behavior described in scenarios/{slug}.md`
    /// line using the explicit `slug` argument below. An empty list with no
    /// `slug` is refused, since the task would carry no item.
    #[arg(long)]
    pub body: Option<Vec<String>>,
    /// Scenario slug rendered as the `scenarios/{slug}.md` pointer line.
    /// Required when `body` is omitted (there would otherwise be no body at
    /// all). When `body` **is** supplied the pointer is still rendered, above
    /// the caller's items — a supplied slug is never silently discarded.
    ///
    /// A caller who wants a bare custom body omits `slug`. Pairs with the slug
    /// passed to `create-scenario` when both primitives are invoked together by the
    /// scenario branch of `/ductus:amend`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub slug: Option<String>,
    /// Heading of an existing `## …` phase container under which the new
    /// task should be appended (e.g., `Phase B — Implementation`). Only
    /// consulted when the target `tasks.md` is phased — i.e., contains
    /// at least one `### N.` heading. In a flat file the argument is
    /// ignored and the task is appended at file bottom as `## N. …`.
    ///
    /// When phased and `parent-heading` is omitted, the primitive
    /// creates a default follow-on phase using the auto-computed letter:
    /// `## Phase {next-letter} — Follow-on scenarios`, where
    /// `{next-letter}` is the next alphabetical letter after existing
    /// `Phase X` labels (defaulting to `A` when none are present).
    ///
    /// When phased and the supplied heading does not match any existing
    /// phase, the primitive refuses with
    /// a heading-not-found error rather than silently
    /// creating a new phase or appending at file bottom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub parent_heading: Option<String>,
    /// Return an existing **pending** task with this exact title and exactly
    /// the checkbox items this call would render, in order, instead of
    /// appending a second one (spec 058). Off by default, so every existing
    /// caller keeps its behavior. The case it exists for is a disposition
    /// task: it has no scenario to key the slug dedup on, and a re-run of an
    /// interrupted `/{project}:implement` must not record the same finding
    /// twice. The body is matched too because two findings can share a
    /// summary, the title, and differ only in the body. A spent section never
    /// matches — the same finding surfacing again after it was dispositioned
    /// is new work.
    #[serde(default)]
    #[arg(long)]
    pub dedup_title: bool,
}

/// Result for `append-task`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AppendTaskResult {
    /// Number of the task: the one just appended (the larger of the highest
    /// number present plus one and the file's `next-task:` counter), or,
    /// when `appended` is `false`, the existing task a dedup guard matched.
    /// A string, since the matched task may carry a hand-inserted suffix
    /// (`11a`) that an integer would drop and so name another task; the one
    /// just appended is digits only, numbered past the highest digits.
    pub task_number: String,
    /// Repo-relative path of the tasks file written.
    pub path: String,
    /// Whether `tasks.md` was created by this invocation. `false` when an
    /// existing file was extended.
    pub created: bool,
    /// Whether a task block was actually written. `false` is the dedup
    /// domain outcome, from either guard: a `slug` was supplied and an existing
    /// task already points at `scenarios/{slug}.md`, or `dedup-title` was set
    /// and a pending task already carries this title and body. Either way
    /// `task_number` names that task rather than a new one and `tasks.md` is
    /// unchanged.
    ///
    /// Reported rather than folded into `created` because the two answer
    /// different questions — `created` is about the *file*, this is about
    /// the *task* — and a caller re-running an interrupted fold needs to
    /// distinguish "recorded now" from "already recorded" (spec 051, AC29).
    pub appended: bool,
}

// -- prune-tasks -------------------------------------------------------------

/// Args for `prune-tasks`. Reduces the target feature's `tasks.md` by
/// dropping spent (fully-checked) task sections, or resetting the file to
/// its template initial state — or, with `all`, every feature's. See
/// `specs/041-task-pruning/data-model.md`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct PruneTasksArgs {
    /// Feature directory name under the spec root. Exactly one of `feature` and
    /// `all` is given.
    #[serde(default)]
    #[arg(long)]
    pub feature: Option<String>,
    /// Walk every feature under the spec root instead of one. Refused with
    /// `force`: a forced reset across the corpus would discard every
    /// in-flight todo under one confirmation.
    #[serde(default)]
    #[arg(long)]
    pub all: bool,
    /// Full reset to the template's initial state, rather than the default
    /// keep-pending prune.
    #[serde(default)]
    #[arg(long)]
    pub reset: bool,
    /// Override the `--reset` status gate on a non-`done` spec.
    #[serde(default)]
    #[arg(long)]
    pub force: bool,
    /// Write the reduced file. When false (the default) the primitive is a
    /// pure preview: it computes and classifies but does not write, and the
    /// file body never leaves the runtime.
    #[serde(default)]
    #[arg(long)]
    pub apply: bool,
}

/// Which reduction the primitive performed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PruneMode {
    /// Drop spent sections; keep every pending section.
    KeepPending,
    /// Reset to the template's initial state.
    Reset,
}

/// Completion state of a task section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Classification {
    /// >= 1 checkbox and every one is checked. Removable.
    Spent,
    /// >= 1 checkbox and at least one is unchecked. Preserved.
    Pending,
    /// Zero checkboxes. Preserved; never classified spent.
    NoCheckbox,
}

/// Outcome of the `--reset` status gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PruneGate {
    /// Keep-pending mode — the gate does not apply.
    NotApplicable,
    /// Reset is permitted (status is `done`, or `force` was supplied).
    Allowed,
    /// Reset refused: status is not `done` and `force` was absent.
    BlockedNeedsForce,
}

/// What prune did with a task section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PruneAction {
    /// The section was dropped from the output.
    Removed,
    /// The section was kept verbatim.
    Kept,
}

/// Line and byte size of a `tasks.md` or `plan.md`, before or after pruning.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SizeSummary {
    /// Line count.
    pub lines: usize,
    /// Byte count.
    pub bytes: usize,
}

/// One compact per-section record. Carries the section's identity,
/// classification, and checkbox counts — never its body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PruneSection {
    /// Task number (e.g., "1", "12").
    pub number: String,
    /// Task heading text.
    pub heading: String,
    /// Containing phase heading, when phased. Absent for flat structure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    /// Completion classification.
    pub classification: Classification,
    /// Task-list checkboxes in the section.
    pub checkbox_total: u32,
    /// Of which are checked.
    pub checkbox_checked: u32,
    /// What prune did with the section.
    pub action: PruneAction,
}

/// One feature's `prune-tasks` reduction. A compact summary; the file body
/// is never included — the token-reduction contract that motivates the
/// primitive performing its own write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PruneTasksSummary {
    /// The reduction performed.
    pub mode: PruneMode,
    /// Whether a write happened. `false` on preview, on `nothing-to-prune`,
    /// and on a blocked reset.
    pub applied: bool,
    /// `--reset` status-gate outcome.
    pub gate: PruneGate,
    /// Spec status, read only when `reset` is set (otherwise absent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Output equals input — nothing spent to prune (keep-pending), or
    /// already template-state (reset).
    pub nothing_to_prune: bool,
    /// Task sections removed.
    pub removed_count: u32,
    /// Task sections kept.
    pub kept_count: u32,
    /// Size before pruning.
    pub size_before: SizeSummary,
    /// Size the tasks file would have after pruning (reported even on a
    /// preview, which computes but does not write it); equal to
    /// `size_before` only on a no-op (nothing to prune).
    pub size_after: SizeSummary,
    /// Per-section classification records. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sections: Option<Vec<PruneSection>>,
    /// Entries in `sections`, in either form.
    pub sections_count: usize,
    /// Repo-relative path to the tasks file.
    pub path: String,
    /// Present when `tasks.md` ends inside an open fenced block or HTML
    /// comment, so no section from `from-line` on was read; an apply of it
    /// writes nothing. Absent when no region was open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unexamined_tail: Option<UnexaminedTail>,
}

/// Result for `prune-tasks`: one feature's summary, at the top level exactly
/// as a single-feature call has always returned it, or — under `all` — the
/// walk. Both halves are flattened, so a result carries the keys of whichever
/// half is present and nothing of the other. The two halves share no key,
/// since serde's flatten consumes a shared key even when that half fails to
/// deserialize: `form` and `lists-file` are the result's own, declared after
/// the halves so they stay last on the wire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PruneTasksResult {
    /// The named feature's reduction; absent under `all`.
    #[serde(flatten)]
    pub summary: Option<PruneTasksSummary>,
    /// Every feature's reduction, one line each; absent when one feature
    /// was named.
    #[serde(flatten)]
    pub walk: Option<PruneWalk<PruneTasksLine>>,
    /// Where the half's lists are (`sections`; under `all`, `features` and
    /// `skipped`): in this result, or past `[artifacts] read-size-bytes` in
    /// the file `lists-file` names (spec 080, AC7).
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the project
    /// root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

/// One feature's line in a `prune-tasks` walk: its summary without the
/// per-section records. A corpus preview prices each spec by its counts and
/// sizes, and the records would carry every task section in the corpus, bulk a corpus
/// preview does not need and past the MCP output cap.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PruneTasksLine {
    /// `--reset` status-gate outcome for this spec.
    pub gate: PruneGate,
    /// The spec's frontmatter status, read for every spec a walk lists, so a
    /// corpus preview can price each row: only a `done` spec can be reopened.
    pub status: String,
    /// Whether this spec's reduction was written.
    pub applied: bool,
    /// Task sections removed.
    pub removed_count: u32,
    /// Task sections kept.
    pub kept_count: u32,
    /// Size before pruning.
    pub size_before: SizeSummary,
    /// Size after pruning.
    pub size_after: SizeSummary,
    /// Repo-relative path to the tasks file.
    pub path: String,
    /// As [`PruneTasksSummary::unexamined_tail`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unexamined_tail: Option<UnexaminedTail>,
}

impl PruneTasksLine {
    /// A spec's line from its summary and its status.
    #[must_use]
    pub fn new(summary: PruneTasksSummary, status: String) -> Self {
        Self {
            gate: summary.gate,
            status,
            applied: summary.applied,
            removed_count: summary.removed_count,
            kept_count: summary.kept_count,
            size_before: summary.size_before,
            size_after: summary.size_after,
            path: summary.path,
            unexamined_tail: summary.unexamined_tail,
        }
    }
}

/// An `all` walk over every feature under the spec root, in the corpus
/// order `feature_dir_cmp` defines.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PruneWalk<T> {
    /// Feature directories walked, including every one skipped but a directory
    /// whose name is not UTF-8 (`name-not-utf8`, never read or counted) and every
    /// one with nothing to reduce, so a clean corpus reads as examined, not as
    /// silence.
    pub examined: u32,
    /// Each feature with something to report, in corpus order, beside its
    /// `feature`: `prune-plan`'s full single-feature summary, or
    /// `prune-tasks`' compact per-spec line (no per-section records).
    /// Absent in the file form. No `default`: serde would bound `T: Default`
    /// for it, and an absent `Option` reads as `None` without one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<PruneWalkEntry<T>>>,
    /// Entries in `features`, in either form.
    pub features_count: usize,
    /// Each feature passed over, with the reason: one without the artifact, or
    /// an applying `prune-tasks` walk's one whose `tasks.md` changed after the
    /// walk read it, which was refused and not written (`BE-TXN-002`). Absent
    /// in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<SkippedFeature>>,
    /// Entries in `skipped`, in either form.
    pub skipped_count: usize,
    /// Entries in `features` that carry an `unexamined-tail`: specs whose
    /// file ends inside an open fenced block or HTML comment and was not
    /// written. Absent at zero, and inline in both forms.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unexamined_count: usize,
}

/// One feature's summary within a walk.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PruneWalkEntry<T> {
    /// Feature directory name.
    pub feature: String,
    /// The feature's summary, its keys beside `feature`.
    #[serde(flatten)]
    pub summary: T,
}

/// A feature a walk passed over, and why.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SkippedFeature {
    /// Feature directory name.
    pub feature: String,
    /// What the feature lacks, why its write was refused, or that its directory's
    /// name is not UTF-8, in which case `feature` is named lossily.
    pub reason: SkipReason,
}

/// Why a walk passed over a feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum SkipReason {
    /// The feature has no `tasks.md`.
    NoTasksFile,
    /// The feature has no `plan.md`.
    NoPlanFile,
    /// An applying walk's reduction of the feature's `tasks.md` was computed,
    /// and the file changed before the write: it was not written, and the
    /// other writer's change stands. A re-run reads the file as it now is
    /// (`BE-TXN-002`, `BE-TXN-004`).
    ChangedSinceRead,
    /// The feature directory's name is not UTF-8, so it has no spelling to
    /// open: named lossily, never read and never counted in `examined`
    /// (022 task 79).
    NameNotUtf8,
}

// -- prune-plan --------------------------------------------------------------

/// Args for `prune-plan`. Reports the `##` sections of a feature's `plan.md`
/// that lie outside the design record, and on `apply` removes the ones the
/// host lists — or, with `all`, previews every feature's. See
/// `specs/041-task-pruning/data-model.md`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct PrunePlanArgs {
    /// Feature directory name under the spec root. Exactly one of `feature` and
    /// `all` is given.
    #[serde(default)]
    #[arg(long)]
    pub feature: Option<String>,
    /// Preview every feature under the spec root instead of one. Refused with
    /// `apply`: each plan section is a judgment about one spec's content.
    #[serde(default)]
    #[arg(long)]
    pub all: bool,
    /// Remove the sections listed in `remove`. When false (the default) the
    /// primitive is a pure preview and writes nothing.
    #[serde(default)]
    #[arg(long)]
    pub apply: bool,
    /// The sections an apply removes, each named by its heading and the
    /// digest the preview reported for it. On the CLI, one
    /// `--remove <digest>:<heading>` per section.
    #[serde(default)]
    #[arg(long = "remove", value_parser = parse_plan_removal)]
    pub remove: Vec<PlanRemoval>,
}

/// One section an apply removes: the heading and digest a preview reported.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PlanRemoval {
    /// The section's heading, as the preview reported it.
    pub heading: String,
    /// The section's digest, as the preview reported it.
    pub digest: String,
}

/// Parse a CLI `--remove <digest>:<heading>`. The digest is hex, so the first
/// `:` ends it and a heading may itself carry colons.
fn parse_plan_removal(raw: &str) -> Result<PlanRemoval, String> {
    let (digest, heading) = split_removal(raw, "heading")?;
    Ok(PlanRemoval { heading, digest })
}

/// A CLI `--remove` value, `<digest>:<what>`, split at its first colon and
/// trimmed: `(digest, what)`, either part empty refused, naming `what`.
fn split_removal(raw: &str, what: &str) -> Result<(String, String), String> {
    let refusal = || format!("expected <digest>:<{what}>, got '{raw}'");
    let (digest, rest) = raw.split_once(':').ok_or_else(refusal)?;
    let (digest, rest) = (digest.trim(), rest.trim());
    if digest.is_empty() || rest.is_empty() {
        return Err(refusal());
    }
    Ok((digest.to_string(), rest.to_string()))
}

/// The analyze finding a plan section outside the design record raises, and
/// the key its stored decision carries: `{family} — {message}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PlanFinding {
    /// Always `plan-record`.
    pub family: String,
    /// `plan.md §{heading} is outside the design record`.
    pub message: String,
}

/// One `##` section of `plan.md` outside the design record. Carries the
/// section's identity, size, and digest — never its text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PlanSection {
    /// The section's heading text.
    pub heading: String,
    /// 1-based position among every `##` section in the plan.
    pub ordinal: u32,
    /// Lines in the section, from its heading to its last non-blank line.
    pub lines: usize,
    /// Bytes in those lines, joined by `\n`.
    pub bytes: usize,
    /// Lowercase-hex sha256 of those lines, joined by `\n`. An apply names
    /// the section by this, and refuses when it no longer matches.
    pub digest: String,
    /// The advisory `/{project}:analyze` records for the section.
    pub finding: PlanFinding,
    /// `analysis.md` stores a person's waiver for this section's finding, under its
    /// key as every stored-decision reader compares keys: prune does not
    /// propose it. A decision kept under an earlier wording is not matched
    /// here; the host matches it by judgment.
    pub decided: bool,
}

/// One feature's `prune-plan` summary. Compact; no section's text is ever
/// included.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PrunePlanSummary {
    /// Repo-relative path to the plan file.
    pub path: String,
    /// The feature has no `plan.md`: nothing was examined, no section is
    /// reported, and nothing is written.
    pub missing: bool,
    /// The spec's frontmatter status.
    pub status: String,
    /// `##` sections read, inside the design record and out, so a zero
    /// `sections-count` over none reads differently from one over sections all in
    /// the record. Named apart from a walk's `examined`, which counts
    /// features, because the two halves of a result share one key space.
    pub sections_examined: u32,
    /// Every section outside the design record, as read before any removal.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sections: Option<Vec<PlanSection>>,
    /// Entries in `sections`, in either form.
    pub sections_count: usize,
    /// Whether the listed sections were removed. `false` on a preview and on
    /// a refused apply.
    pub applied: bool,
    /// Headings in `remove` with no section of that heading and digest left:
    /// the section changed or went since the preview. Non-empty means the
    /// whole apply was refused and nothing was written.
    pub stale_sections: Vec<String>,
    /// Size of the plan as read.
    pub size_before: SizeSummary,
    /// Size after the call: on a preview, the size were every undecided
    /// section removed; on an apply, the size written, or `size-before` when
    /// it was refused.
    pub size_after: SizeSummary,
    /// On a call against a `done` spec — the one status prune reopens —
    /// whether the change since HEAD takes the `done → in-progress`
    /// back-edge: `tasks.md` adds an unchecked checkbox to HEAD's. A `plan.md`
    /// edit never does (§spec-lifecycle). A preview answers for the tree as
    /// it stands, so a reopen from edits made before the run is known before
    /// anything is written; an apply answers for the tree it leaves, computed
    /// before its write. Absent on any other status, which means not
    /// computed, never `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reopen_required: Option<bool>,
    /// Present when `plan.md` ends inside an open fenced block or HTML
    /// comment, so no section from `from-line` on was read; an apply of it
    /// removes nothing. Absent when no region was open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unexamined_tail: Option<UnexaminedTail>,
}

/// Result for `prune-plan`: one feature's summary, at the top level, or —
/// under `all` — the walk, shaped as `prune-tasks`' result is: the halves
/// share no key, and `form` and `lists-file` are the result's own. A walk's
/// entries carry neither: the walk is bounded whole.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PrunePlanResult {
    /// The named feature's summary; absent under `all`.
    #[serde(flatten)]
    pub summary: Option<PrunePlanSummary>,
    /// Every feature's preview; absent when one feature was named.
    #[serde(flatten)]
    pub walk: Option<PruneWalk<PrunePlanSummary>>,
    /// Where the half's lists are (`sections`; under `all`, `features` and
    /// `skipped`): in this result, or past `[artifacts] read-size-bytes` in
    /// the file `lists-file` names (spec 080, AC7).
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the project
    /// root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- prune-review ------------------------------------------------------------

/// Args for `prune-review`. Reports what a feature's `review.md` holds that its next
/// unrestricted review would not carry, and on `apply` removes it — or, with `all`, does
/// so for every feature's from one walk of the history (spec 086). See
/// `specs/041-task-pruning/data-model.md` §`prune-review`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct PruneReviewArgs {
    /// Feature directory name under the spec root. Exactly one of `feature` and `all` is
    /// given.
    #[serde(default)]
    #[arg(long)]
    pub feature: Option<String>,
    /// Every feature's `review.md` instead of one, from one walk of the history.
    #[serde(default)]
    #[arg(long)]
    pub all: bool,
    /// Write the drops and rewrites the preview reported. When false (the default) the
    /// primitive is a pure preview and writes nothing.
    #[serde(default)]
    #[arg(long)]
    pub apply: bool,
    /// The `digest` one feature's preview reported, which its apply requires and compares
    /// with the edits it derives again, refusing when they differ. Refused with `all`.
    #[serde(default)]
    #[arg(long)]
    pub digest: Option<String>,
    /// Under `all`, each record's `digest` from the walk's preview, keyed by its feature:
    /// an applying walk writes a record only when its edits are still the ones its digest
    /// names, and leaves one it holds no digest for unwritten. Refused with `feature`. On
    /// the CLI, `--digests-json FILE`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[arg(skip)]
    pub digests: BTreeMap<String, String>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `digests` argument as the MCP tool takes it.
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `PruneProjectArgs::replace_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub digests_json: Option<String>,
}

/// Which list of a review record an entry is dropped from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewRecordList {
    /// `decisions:`.
    Decisions,
    /// `waivers:`.
    Waivers,
}

/// One stored decision, or one waiver anchor, `prune-review` drops: on a file still on
/// disk that does not belong to the spec.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReviewRecordDrop {
    /// The list it is dropped from.
    pub list: ReviewRecordList,
    /// A decision's key, or a waiver's rule.
    pub entry: String,
    /// The file it is anchored to.
    pub file: String,
}

/// One feature's `prune-review` summary. Compact: no entry's text beyond its key, rule
/// and file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PruneReviewSummary {
    /// Repo-relative path to the review record.
    pub path: String,
    /// The feature has no `review.md`: nothing was examined and nothing is written.
    pub missing: bool,
    /// The record carries `fix-rounds-open: true`, so it is left as it is for the run
    /// that holds it, and nothing is examined or written.
    pub fix_rounds_open: bool,
    /// Each decision and waiver anchor dropped. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drops: Option<Vec<ReviewRecordDrop>>,
    /// Entries in `drops`, in either form.
    pub drops_count: usize,
    /// How many `## Excluded from scope` lines still name the specs that claimed their
    /// path, each rewritten as the path alone. A count, never a list: the record's text,
    /// which the digest covers, decides them.
    pub rewrites_count: usize,
    /// Lowercase-hex sha256 of the record as read and of the drops derived from it,
    /// which an apply passes back; absent when nothing was examined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
    /// Whether the spec's files could be told: `not-examined`, as in a shallow clone,
    /// drops nothing, and `ownership-reason` says why. Absent when nothing was examined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership: Option<OwnershipState>,
    /// Why ownership was not examined, present only then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership_reason: Option<String>,
    /// Entries in `unreadable`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unreadable_count: usize,
    /// Each file the spec's ownership walk found a commit attributed to it changed
    /// whose name is not UTF-8, by its lossy spelling, which no reader opens (spec
    /// 083, AC31): no record entry, which is text, can name one, so it decides no
    /// verdict and `ownership` stays `examined`. Sorted by the files' bytes; absent
    /// when none, and in the file form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<String>,
    /// Whether the record was written: `false` on a preview, and on an apply with
    /// nothing to drop or rewrite.
    pub applied: bool,
    /// Size of the record as read.
    pub size_before: SizeSummary,
    /// Size with the drops and rewrites made: on an apply, the size written.
    pub size_after: SizeSummary,
}

/// Why a `prune-review` walk passed over a feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewSkipReason {
    /// The feature has no `review.md`.
    NoReviewRecord,
    /// The record carries `fix-rounds-open: true`, held for its run.
    FixRoundsOpen,
    /// The record, or its `decisions:` or `waivers:` list, could not be read, or
    /// the feature directory's name is not UTF-8, so the record has no spelling
    /// to open (named lossily, `detail` says so).
    RecordUnreadable,
    /// The record is, or lies under, a link leaving the project: never read or written.
    OutsideProject,
    /// The record could not be pruned without rewriting what it does not drop.
    Unsplicable,
    /// An applying walk's edits for the record are not those its digest names, or the
    /// record changed between the read and the write: it was not written, and the other
    /// writer's change stands (`BE-TXN-002`). A preview reads it as it now is.
    ChangedSinceRead,
}

/// A feature a `prune-review` walk passed over, and why.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReviewSkipped {
    /// Feature directory name.
    pub feature: String,
    /// Why it was passed over.
    pub reason: ReviewSkipReason,
    /// The error, for a record that could not be read or pruned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// A `prune-review` walk over every feature under the spec root, in corpus order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PruneReviewWalk {
    /// Feature directories walked, skipped ones but a directory whose name is not
    /// UTF-8 (skipped unread, never counted) and ones with nothing to prune
    /// included.
    pub examined: u32,
    /// Each feature with a drop, a rewrite, ownership not examined or an owned file
    /// it names unreadable, in corpus order,
    /// `applied` on each an applying walk wrote. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<PruneWalkEntry<PruneReviewSummary>>>,
    /// Entries in `features`, in either form.
    pub features_count: usize,
    /// Each feature passed over, with the reason. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<ReviewSkipped>>,
    /// Entries in `skipped`, in either form.
    pub skipped_count: usize,
}

/// Result for `prune-review`: one feature's summary at the top level, or under `all` the
/// walk, the halves sharing no key, and `form` and `lists-file` the result's own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PruneReviewResult {
    /// The named feature's summary; absent under `all`.
    #[serde(flatten)]
    pub summary: Option<PruneReviewSummary>,
    /// Every feature's preview; absent when one feature was named.
    #[serde(flatten)]
    pub walk: Option<PruneReviewWalk>,
    /// Where the half's lists are (`drops`; under `all`, `features` and `skipped`): in
    /// this result, or past `[artifacts] read-size-bytes` in the file
    /// `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the project root: a JSON
    /// object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- rewrite-decision --------------------------------------------------------

/// Args for `rewrite-decision`: replace one stored waiver, or a person's deferral of
/// a real bug, in a review record with the decision a person re-judged for it (spec
/// 079, AC33). See
/// `specs/079-review-and-analysis-work-converges/data-model.md`
/// §`rewrite-decision`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct RewriteDecisionArgs {
    /// Feature directory name whose `review.md` holds the decision. Exactly one
    /// of `feature` and `project` is given.
    #[serde(default)]
    #[arg(long)]
    pub feature: Option<String>,
    /// The project record, `{specs-root}/review.md`, in place of a feature's.
    #[serde(default)]
    #[arg(long)]
    pub project: bool,
    /// The stored decision's key, compared once each is flattened to one line.
    #[arg(long)]
    pub key: String,
    /// The `decided-at` the stored decision held when it was judged; refused when
    /// it holds another.
    #[arg(long)]
    pub from_decided_at: String,
    /// The decision: `fixed`, which removes the entry, `deferred` with its work,
    /// or `waived` with its reason. On the CLI, `--disposition-json FILE`.
    #[serde(default)]
    #[arg(skip)]
    pub disposition: Disposition,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `disposition` argument as the MCP tool takes it.
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `PruneReviewArgs::digests_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub disposition_json: Option<String>,
    /// Mark the entry `real-bug: true` (spec 079, AC34). A stored mark is kept
    /// either way.
    #[serde(default)]
    #[arg(long)]
    pub real_bug: bool,
    /// Who made the decision — `git config user.email`. Required for a deferral
    /// or a waiver; `rule` is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub decided_by: Option<String>,
}

/// One stored decision's fields as its record holds them, each absent when the
/// entry holds none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct StoredDecisionEntry {
    /// Its key.
    pub key: String,
    /// `deferred` or `waived`.
    pub outcome: String,
    /// A deferral's pipeline work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// A deferral's task in its `tasks.md` target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// A deferral's external work item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work_item: Option<String>,
    /// A waiver's reason, or a deferral's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// How many findings share a violation's key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covers: Option<u32>,
    /// It is a broken contract's decision.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub contract_break: bool,
    /// It is a real bug's decision.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub real_bug: bool,
    /// When it was decided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_at: Option<String>,
    /// Who decided it, or `rule`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<String>,
}

/// Result for `rewrite-decision`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RewriteDecisionResult {
    /// The record rewritten, from the project root.
    pub path: String,
    /// The entry the record applied for the key, as it stood.
    pub before: StoredDecisionEntry,
    /// The entry written in its place; absent for `fixed`, which removes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<StoredDecisionEntry>,
    /// How many entries under the key were removed, a later duplicate included.
    pub removed_count: usize,
    /// The file added to `open-findings`, when the decision leaves a real bug or a
    /// broken contract open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_finding: Option<String>,
    /// The file taken out of `open-findings`, when a real bug's waiver replaces the
    /// deferral that held it open (spec 079, task 56).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_finding: Option<String>,
}

// -- prune-project -----------------------------------------------------------

/// Args for `prune-project`. Segments the four project files — `AGENTS.md`
/// and the spec root's `system.md`, `events.md` and `errors.md` — and their
/// parts into entries, and on `apply` removes, replaces or creates what the
/// host lists, or makes the one `move` it names (spec 087).
/// Takes no feature. See `specs/041-task-pruning/data-model.md`
/// §`prune-project`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct PruneProjectArgs {
    /// Perform the listed removals, replacements and creations, or the
    /// `move`. When false (the default) the primitive is a pure preview and
    /// writes nothing.
    #[serde(default)]
    #[arg(long)]
    pub apply: bool,
    /// The entries an apply deletes, each named by the path and digest a
    /// preview reported. On the CLI, one `--remove <digest>:<path>` per entry.
    #[serde(default)]
    #[arg(long = "remove", value_parser = parse_entry_removal)]
    pub remove: Vec<EntryRemoval>,
    /// The entries an apply replaces, each with the text that takes its
    /// place. On the CLI, `--replace-json FILE`: the text may span lines.
    #[serde(default)]
    #[arg(skip)]
    pub replace: Vec<EntryReplacement>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `replace` argument as the MCP tool takes it (spec 022).
    // `#[serde(skip)]` keeps it out of the MCP schema, as
    // `ApplyManifestArgs::entries_json` is.
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub replace_json: Option<String>,
    /// The homes an apply creates from their template when absent. On the
    /// CLI, one `--create <kind>` each.
    #[serde(default)]
    #[arg(long = "create", value_enum)]
    pub create: Vec<ProjectHome>,
    /// One move of a `move-candidates` file into a parts directory (spec
    /// 087): a preview runs the literal search for its referrers, and an
    /// apply naming it, and nothing else, makes the move with the referrers
    /// the operator confirmed. On the CLI, `--move-json FILE`.
    #[serde(default, rename = "move", skip_serializing_if = "Option::is_none")]
    #[arg(skip)]
    pub move_file: Option<FileMove>,
    /// CLI-only: path to a JSON file, read from a staging directory, holding the
    /// `move` argument as the MCP tool takes it (spec 087).
    #[serde(skip)]
    #[arg(long, value_name = "PATH")]
    pub move_json: Option<String>,
}

/// One move of a project-file pointer's target into a parts directory (spec
/// 087).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct FileMove {
    /// The file to move, project-relative: a `move-candidates` path.
    pub from: String,
    /// Where it goes, project-relative: a new markdown file directly under a
    /// parts directory.
    pub to: String,
    /// On an apply, the referrers the operator confirmed, each a path the
    /// preview's search listed: each is rewritten, and a found one left out is
    /// kept as it is. Empty on a preview, which finds them.
    #[serde(default)]
    pub referrers: Vec<String>,
}

/// A markdown file a project file or part links to that a move could take
/// into a parts directory (spec 087).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct MoveCandidate {
    /// Its project-relative path.
    pub path: String,
    /// Each project file and part linking it, in subject order.
    pub linked_from: Vec<String>,
}

/// A tracked file the move's literal search found holding `from`'s path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct MoveReferrer {
    /// Its project-relative path.
    pub path: String,
    /// How many times it holds `from`'s path with a boundary on each side,
    /// each an occurrence an apply rewrites.
    pub occurrences: usize,
}

/// One entry an apply deletes: the path and digest a preview reported.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct EntryRemoval {
    /// The project file holding the entry, as the preview reported it.
    pub path: String,
    /// The entry's digest, as the preview reported it.
    pub digest: String,
}

/// One entry an apply replaces, and the text that takes its place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct EntryReplacement {
    /// The project file holding the entry, as the preview reported it.
    pub path: String,
    /// The entry's digest, as the preview reported it.
    pub digest: String,
    /// The replacement text, which may span lines.
    pub with: String,
}

/// Parse a CLI `--remove <digest>:<path>`. The digest is hex, so the first
/// `:` ends it.
fn parse_entry_removal(raw: &str) -> Result<EntryRemoval, String> {
    let (digest, path) = split_removal(raw, "path")?;
    Ok(EntryRemoval { path, digest })
}

/// A home `prune-project` can create from its template.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::ValueEnum,
)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectHome {
    /// `system.md` under the spec root.
    System,
    /// `events.md` under the spec root.
    Events,
    /// `errors.md` under the spec root.
    Errors,
}

/// Which of the four project files a subject is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectFileKind {
    /// `AGENTS.md` at the project root.
    Agents,
    /// `system.md` under the spec root.
    System,
    /// `events.md` under the spec root.
    Events,
    /// `errors.md` under the spec root.
    Errors,
}

/// Whether a project file could be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectFileState {
    /// It exists and was read.
    Present,
    /// It does not exist — a state, never "clean".
    Absent,
    /// It exists but could not be read, so it contributes no entries.
    Unreadable,
    /// It is, or lies under, a symbolic link that resolves outside the
    /// project (BE-INPUT-004), so it was neither read nor written and
    /// contributes no entries. A file that is simply not there is `absent`.
    OutsideProject,
}

/// One subject of the walk, as read: a project file, or a part of one (`part-of`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ProjectFile {
    /// Project-relative path.
    pub path: String,
    /// Which project file it is.
    pub kind: ProjectFileKind,
    /// Whether it was read.
    pub state: ProjectFileState,
    /// Its length on disk. Present exactly when `state` is `present`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// Whether `bytes` is over the threshold; a file at it is not. Present
    /// exactly when `state` is `present`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over_limit: Option<bool>,
    /// Present when the file ends inside an open HTML comment or an open
    /// managed region, so the lines from there to its end are in no entry:
    /// they were not examined. `prune-project` never reports `open-fence`: it
    /// keeps an unterminated fence as a block entry. Absent when the whole
    /// file was walked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unexamined_tail: Option<UnexaminedTail>,
    /// On a part's record, the project-relative path of the project file
    /// whose parts directory holds it (spec 087). Absent on the four project
    /// files' records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_of: Option<String>,
}

/// Why the lines of a file's tail were not read as entries or sections.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum TailCause {
    /// A fence with no closer: every line after it is fenced text. Reported
    /// by `prune-tasks` and `prune-plan`, never by `prune-project`.
    OpenFence,
    /// A `<!--` with no closing `-->`: every line after it is comment text.
    OpenComment,
    /// A `<!-- BEGIN {marker} -->` with no `<!-- END {marker} -->`: every line
    /// after it is inside a region `/ductus` owns.
    UnterminatedManagedRegion,
}

/// The part of a file not read as entries or sections because a region never
/// closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct UnexaminedTail {
    /// 1-based line the open region begins on; that line and every one after
    /// it were not read as entries or sections.
    pub from_line: usize,
    /// What is left open.
    pub cause: TailCause,
}

/// What shape of markdown an entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum EntryKind {
    /// A `###`-or-deeper heading and its body.
    Heading,
    /// A top-level list item and its nested lines.
    Item,
    /// A table body row.
    Row,
    /// Any other blank-line-separated run of lines.
    Block,
}

/// One entry of a project file. Carries its locator, size and digest — never
/// its text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ProjectEntry {
    /// Project-relative path of the file holding it.
    pub path: String,
    /// The enclosing `##` heading's text; absent in the preamble.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    /// What shape the entry is.
    pub kind: EntryKind,
    /// 1-based line of its first line.
    pub start_line: usize,
    /// 1-based line of its last non-blank line.
    pub end_line: usize,
    /// Bytes in its text: its lines joined by `\n`.
    pub bytes: usize,
    /// Lowercase-hex sha256 of its text. An apply names the entry by this,
    /// and refuses when it no longer matches.
    pub digest: String,
    /// The event type or error code an `events.md` or `errors.md` entry
    /// catalogs; absent elsewhere, and when the entry names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    /// Every searched file holding `identifier` literally. Present exactly
    /// when `identifier` is and the search ran, so a search that could not
    /// run never reads as zero hits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hits: Option<Vec<String>>,
}

/// Whether the literal search ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum SearchState {
    /// The tracked files were read.
    Ran,
    /// No repository could be opened, so no file was searched.
    Unavailable,
}

/// A literal search: the one behind a catalog entry's removal proposal, or
/// a move's search for its referrers (spec 087).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ProjectSearch {
    /// Whether it ran.
    pub state: SearchState,
    /// Tracked files read: for the catalog search, those outside the spec
    /// root, every subject — the four project files and their parts —
    /// excepted; for a move's, every tracked file but `from`. Present when it
    /// ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_searched: Option<usize>,
    /// Why it could not run. Present when it did not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Tracked files left unread because each is, or lies under, a symbolic
    /// link resolving outside the project (BE-INPUT-004), as project-relative
    /// paths in search order. Present when it ran, inline while the result
    /// fits the read size; in the file form it is absent and the file
    /// `lists-file` names holds it under the key `outside-project`, or
    /// `move-outside-project` for a move's search. A file listed here is not
    /// in `files-searched`. The catalog search checks one only when an
    /// identifier is searched for, since otherwise nothing is read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside_project: Option<Vec<String>>,
    /// Files in `outside-project`, in either form. Present when it ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside_project_count: Option<usize>,
    /// Tracked files the search could not read: a permission denied, a
    /// directory where the index has a file (a submodule's), a file deleted
    /// from the working tree; and one whose tracked path is not UTF-8, which has
    /// no spelling a read can open and is named lossily after the files read, when
    /// an identifier is searched for or a move's search runs. Project-relative
    /// paths in search order, so a search that skipped one never reads like one
    /// that searched it (`QUAL-CLAIM-001`). Present when it ran, inline while the
    /// result fits
    /// the read size; in the file form it is absent and the file
    /// `lists-file` names holds it under the key `unreadable`, or
    /// `move-unreadable` for a move's search. A file listed here is not in
    /// `files-searched`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreadable: Option<Vec<String>>,
    /// Files in `unreadable`, in either form. Present when it ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreadable_count: Option<usize>,
}

/// Result for `prune-project`. Compact; no entry's text is ever included.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PruneProjectResult {
    /// The threshold `over-limit` is judged against.
    pub threshold: ReadSizeThreshold,
    /// All four subjects, in subject order, as read before any write.
    pub files: Vec<ProjectFile>,
    /// One record per part of a project file (spec 087), each a subject
    /// after the four files, in `check-artifact-size`'s part order, with
    /// `part-of` naming its project file, as read before any write. A part
    /// that cannot be read is listed in its state and contributes no
    /// entries. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_files: Option<Vec<ProjectFile>>,
    /// Records in `part-files`, in either form.
    #[serde(default)]
    pub part_files_count: usize,
    /// The integrity findings over the parts, as `check-artifact-size` lists
    /// them, for the preview to show. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_findings: Option<Vec<PartFinding>>,
    /// Entries in `part-findings`, in either form.
    #[serde(default)]
    pub part_findings_count: usize,
    /// Each directory under `.ductus/docs/` that could not be listed, so the
    /// parts it holds are unknown, never none: one that is, or lies under, a
    /// symbolic link resolving outside the project, or that cannot be read.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts_unlisted: Option<Vec<String>>,
    /// Directories in `parts-unlisted`, in either form.
    #[serde(default)]
    pub parts_unlisted_count: usize,
    /// Each markdown file inside the project that exists and that a project
    /// file or part links to, outside every parts directory, the spec root
    /// and `.ductus/`, and other than `AGENTS.md`, sorted by path: what a
    /// `move` may take into a parts directory (spec 087). The host judges
    /// which is a part. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub move_candidates: Option<Vec<MoveCandidate>>,
    /// Records in `move-candidates`, in either form.
    #[serde(default)]
    pub move_candidates_count: usize,
    /// Where `entries` is: in this result, or past the read size in the file
    /// `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// Every entry of every present file, the four project files' then the
    /// parts', in file and line order, as read before any write, each with
    /// its `hits`. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entries: Option<Vec<ProjectEntry>>,
    /// Entries in `entries`, in either form.
    #[serde(default)]
    pub entries_count: usize,
    /// In the file form, the file holding `entries` whole, from the project
    /// root: a JSON object with the keys `entries`, `part-files`,
    /// `part-findings`, `parts-unlisted` and `move-candidates`, each present
    /// even when empty, the keys `outside-project` and `unreadable` when the
    /// search ran, and on a preview with `move` whose search ran, the keys
    /// `move-referrers`, `move-outside-project` and `move-unreadable`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
    /// The literal search for the catalog identifiers. Present on a preview,
    /// absent on an apply, which reads no source for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<ProjectSearch>,
    /// The literal search for `move`'s `from` over every tracked file but
    /// `from`, the spec root included (spec 087). Present on a preview with
    /// `move`; in the file form its `outside-project` and `unreadable` are
    /// under the lists file's keys `move-outside-project` and
    /// `move-unreadable`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub move_search: Option<ProjectSearch>,
    /// Each tracked file `move-search` found holding `from`'s path, in path
    /// order, with its occurrences: the referrers the operator confirms.
    /// Present on a preview with `move` whose search ran; absent in the file
    /// form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub move_referrers: Option<Vec<MoveReferrer>>,
    /// Records in `move-referrers`, in either form, when its search ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub move_referrers_count: Option<usize>,
    /// Whether the apply wrote everything it listed. `false` on a preview,
    /// on an apply refused as stale (nothing written, creations included),
    /// and on one where a file changed after it was read (`refused` names it,
    /// `written` the files that were written anyway). An apply with `move`
    /// is `true` exactly when it moved: `to` written, each confirmed referrer
    /// rewritten and `from` removed.
    pub applied: bool,
    /// Each listed removal or replacement with no entry of that path and
    /// digest left to claim. Non-empty means the whole apply was refused and
    /// nothing was written, creations included.
    pub stale_entries: Vec<EntryRemoval>,
    /// On an apply with `move`, each confirmed referrer the search would not
    /// find: untracked, `from` itself, outside the project, unreadable, or
    /// holding no occurrence of `from`'s path. Non-empty means the whole
    /// apply was refused and nothing was written. Absent on any other call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stale_referrers: Option<Vec<String>>,
    /// The homes created from their template.
    pub created: Vec<ProjectHome>,
    /// The homes listed in `create` that already existed, left as they are,
    /// including one a writer created since the apply looked.
    pub kept: Vec<ProjectHome>,
    /// The project files and parts an apply rewrote, in subject order, each
    /// project-relative. For an apply with `move`, `to` and then each
    /// referrer it rewrote, in path order.
    #[serde(default)]
    pub written: Vec<String>,
    /// The project files and parts an apply refused to rewrite because each changed
    /// after the apply read it (`BE-TXN-002`), in subject order. Each is left
    /// as the other writer made it, and its listed removals and replacements
    /// are unapplied: re-run the preview and the apply to read it as it now
    /// is. The rest of the apply was written. For an apply with `move`, each
    /// of `to`, the confirmed referrers and `from` found changed under the
    /// one lock hold the move takes, and then nothing was written: a move is
    /// whole or absent.
    #[serde(default)]
    pub refused: Vec<String>,
    /// Each key in `[artifacts]` no reader recognizes, named as
    /// `check-artifact-size` names it (`CFG-ENV-012`).
    #[serde(default)]
    pub notices: Vec<String>,
}

// -- migrate-session-file ----------------------------------------------------

/// Args for `migrate-session-file`. Translates a pre-0.10.0 legacy
/// session JSON at `legacy-path` into the consolidated
/// `<repo>/.ductus/session.toml` and deletes the legacy file. The
/// destination is hardcoded (it's the runtime's `SESSION_FILE`
/// constant) so the migration cannot drift from the runtime's read
/// path.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct MigrateSessionFileArgs {
    /// Repo-relative path of the legacy session JSON, host-supplied
    /// from the bootstrap-substituted `{cli-config-dir}/{project}-session.json`
    /// template (e.g., `.claude/gov-session.json`,
    /// `.claude/acme-session.json`).
    /// Validated as relative-and-no-`..`, and refused unless it is
    /// `<config-dir>/<name>-session.json`, since the primitive deletes it
    /// (spec 022).
    #[arg(long)]
    pub legacy_path: String,
}

/// Result for `migrate-session-file`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct MigrateSessionFileResult {
    /// Repo-relative path of the legacy file the primitive operated on
    /// (echoes the input `legacy-path`).
    pub source: String,
    /// Repo-relative path of the consolidated session file. Always
    /// `.ductus/session.toml` (the runtime's `SESSION_FILE` constant).
    pub dest: String,
    /// `"migrated"` — legacy file translated into a fresh
    /// `.ductus/session.toml` and deleted.
    /// `"kept-existing"` — `.ductus/session.toml` already existed; the
    /// new file was left untouched and the legacy file was deleted.
    /// `"no-legacy"` — no legacy file present at `legacy-path`; no-op.
    pub action: String,
    /// `true` when the legacy file was removed from disk; `false` only
    /// when `action == "no-legacy"`.
    pub legacy_deleted: bool,
}

// -- write-session -----------------------------------------------------------

/// Args for `write-session`. Sets the session state at the active
/// session file — the newest existing of `.ductus/session.toml`,
/// `.govern/session.toml`, or the legacy root `.govern.session.toml`, per
/// [`crate::schema::paths`]'s `SESSION_CHAIN` (the `/ductus` migration is the
/// sole cutover); gitignored either way. The `scenario` and `scenario-path` fields
/// are paired — both must be supplied together or both omitted; omitting
/// both clears any previously set scenario.
///
/// Three write shapes, in precedence order:
///
/// 1. **Clear write** (`clear: true`) — removes the target block
///    (feature / path / scenario / scenario-path / set-at) while
///    preserving `cli-config-dir`. Mutually exclusive with every target
///    field; `cli-config-dir` may still be supplied and overrides the
///    preserved value.
/// 2. **Target write** (`feature` + `path`) — sets the target and a
///    fresh `set-at`, preserving `cli-config-dir`.
/// 3. **Host-config write** (only `cli-config-dir`) — sets the agent
///    identity, preserving the existing target.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct WriteSessionArgs {
    /// Feature slug (e.g., `022-deterministic-runtime`). Supplying it makes
    /// this a *target write* — feature, path, scenario, and a fresh `set-at`
    /// are written, preserving the per-contributor `cli-config-dir`. Omit it
    /// (supplying only `cli-config-dir`) for a *host-config write* that sets
    /// the agent identity while preserving the existing target. Must be
    /// supplied together with `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
    /// Repo-relative spec directory (e.g., `specs/022-deterministic-runtime`).
    /// The TOML key in the written session file is `path`, matching the
    /// convention used by `dashboard`'s reader and by host-written
    /// sessions in adopter repos pre-consolidation. Must be supplied
    /// together with `feature`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub path: Option<String>,
    /// Optional scenario slug. Must be supplied iff `scenario-path` is set,
    /// and only on a target write (with `feature`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub scenario: Option<String>,
    /// Optional repo-relative scenario file path. Must be supplied iff
    /// `scenario` is set. Stored as `scenario-path` (kebab-case) in the
    /// written session TOML.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub scenario_path: Option<String>,
    /// Optional per-contributor agent config-dir name (`.claude`, `.pi`).
    /// Written to the gitignored session file by `/ductus` so a teammate's
    /// agent choice never lands in committed config. Read back when the
    /// runtime locates an installed command file. On a target write it is
    /// preserved from the existing file unless supplied here.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "cli-config-dir"
    )]
    #[arg(long = "cli-config-dir")]
    pub cli_config_dir: Option<String>,
    /// Clear mode: remove the target block (feature / path / scenario /
    /// scenario-path / set-at) while preserving the per-contributor
    /// `cli-config-dir`. Mutually exclusive with a target write —
    /// supplying `clear` together with any of `feature`, `path`,
    /// `scenario`, or `scenario-path` is rejected. A `cli-config-dir`
    /// supplied alongside `clear` still applies (the supplied value
    /// overrides the preserved one).
    #[serde(default)]
    #[arg(long)]
    pub clear: bool,
}

/// Result for `write-session`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct WriteSessionResult {
    /// Repo-relative path of the written session file — the active file
    /// the write resolved: the newest existing of `.ductus/session.toml`,
    /// `.govern/session.toml`, or the legacy root `.govern.session.toml`,
    /// per [`crate::schema::paths`]'s `SESSION_CHAIN`; kept on the result for
    /// symmetry with other write primitives' return shapes.
    pub path: String,
    /// `true` when the file did not exist before this call, `false` when
    /// an existing file was overwritten in place.
    pub created: bool,
    /// Display label of the writing process's session identity (spec 062);
    /// absent when the process is unidentified and wrote the default alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// Repo-relative per-process file written — by a target or clear write
    /// from an identified process; a host-config write stores none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_path: Option<String>,
    /// Other unexpired sessions targeting the feature just written — the
    /// writer's co-target notice. Empty on clear and host-config writes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub peers: Vec<SessionPeer>,
    /// Labels of per-process targets the expiry sweep removed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub expired: Vec<String>,
    /// Repo-relative session files the write could not read — a file that
    /// does not parse, or whose `used-at` the sweep cannot read: another
    /// session's are left in place, and the writer's own record and the shared
    /// default are the files this write replaced (the default's
    /// `cli-config-dir` is then not carried forward).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<String>,
    /// A pending removal notice this write replaced — a fold or consolidation
    /// that moved this session's target — delivered here so a write never
    /// discards it undelivered.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<SessionNotice>,
}

// -- session core (spec 062) --------------------------------------------------

/// A session target: a feature, and optionally a scenario under it. The same
/// shape the shared default and every per-process file carry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SessionTarget {
    /// Feature directory name (e.g., `055-example`).
    pub feature: String,
    /// Repo-relative spec directory (e.g., `specs/055-example`).
    pub path: String,
    /// Targeted scenario slug, when a scenario is targeted.
    pub scenario: Option<String>,
    /// Repo-relative scenario file, present with `scenario`.
    pub scenario_path: Option<String>,
}

impl SessionTarget {
    /// `feature`, or `feature/scenario` when a scenario is targeted — the
    /// form `/{project}:target` accepts.
    #[must_use]
    pub fn display(&self) -> String {
        match &self.scenario {
            Some(scenario) => format!("{}/{scenario}", self.feature),
            None => self.feature.clone(),
        }
    }
}

/// Where a resolved target came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum SessionSource {
    /// The process's own target.
    Own,
    /// The process had none of its own and adopted the shared default, which
    /// is now pinned as its own.
    Adopted,
    /// An unidentified process reading the shared default.
    Default,
    /// The process cleared its target, or had it cleared: no target, and the
    /// default is not adopted in its place.
    Cleared,
    /// No target anywhere to resolve.
    None,
}

/// What a session notice reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum SessionNoticeKind {
    /// The process adopted the shared default as its own target.
    Adopted,
    /// Other sessions target the same feature.
    CoTarget,
    /// A fold removed the process's target and re-targeted it upstream.
    Folded,
    /// A consolidation removed the process's target and cleared it.
    Consolidated,
}

/// One notice for the host to display, once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SessionNotice {
    /// What the notice reports.
    pub kind: SessionNoticeKind,
    /// The rendered sentence the host displays verbatim.
    pub message: String,
}

/// Another session targeting the same feature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SessionPeer {
    /// The other session's display label.
    pub session: String,
    /// The feature both sessions target.
    pub feature: String,
    /// The other session's scenario, when it targets one.
    pub scenario: Option<String>,
    /// When the other session last resolved or wrote its target: its record's used-at
    /// verbatim, ISO 8601 UTC when the runtime wrote it; null when it holds none.
    pub last_used: Option<String>,
}

// -- resolve-session ---------------------------------------------------------

/// Args for `resolve-session`. None: the identity is read from the runtime
/// process's own environment (`DUCTUS_SESSION`, then a platform session id),
/// which is the whole point — the host cannot pass what it may not read. The
/// empty struct preserves clap-derive consistency with every other primitive.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ResolveSessionArgs {}

/// Result for `resolve-session` (spec 062 data model).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ResolveSessionResult {
    /// Display label of the process's session identity; `null` when the
    /// process is unidentified and resolved the shared default.
    pub identity: Option<String>,
    /// Where the target came from.
    pub source: SessionSource,
    /// The resolved target; `null` for `cleared` and `none`.
    pub target: Option<SessionTarget>,
    /// Notices for the host to display, each once.
    pub notices: Vec<SessionNotice>,
    /// Repo-relative session files that could not be parsed while checking
    /// for other sessions on the same feature — named rather than read as
    /// "none" (spec 062, AC22). Omitted when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<String>,
}

// -- retarget-sessions -------------------------------------------------------

/// Why `retarget-sessions` is running: which removal took the directory.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::ValueEnum,
)]
#[serde(rename_all = "kebab-case")]
pub enum RetargetCause {
    /// `/{project}:fold`: the content moved upstream, so every session naming
    /// the folded spec follows it there. Requires a new target.
    Fold,
    /// `/{project}:consolidate`: the surviving spec is one nobody chose to
    /// work on, so every session naming the removed spec is cleared. Requires
    /// `clear`.
    Consolidate,
}

/// Args for `retarget-sessions` (spec 062): after a fold or consolidation
/// removes `from`'s directory, re-point or clear every session in the working
/// tree that names it — the shared default and every per-process target.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct RetargetSessionsArgs {
    /// The removed feature's directory name.
    #[arg(long)]
    pub from: String,
    /// Which removal ran: `fold` re-targets, `consolidate` clears.
    #[arg(long, value_enum)]
    pub cause: RetargetCause,
    /// The new target's feature, for a fold. Supplied with `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
    /// The new target's repo-relative spec directory. Supplied with
    /// `feature`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub path: Option<String>,
    /// The new target's scenario slug, when the fold created one. Supplied
    /// with `scenario-path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub scenario: Option<String>,
    /// The new target's repo-relative scenario file. Supplied with
    /// `scenario`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub scenario_path: Option<String>,
    /// Clear rather than re-target, for a consolidation.
    #[serde(default)]
    #[arg(long)]
    pub clear: bool,
}

/// Result for `retarget-sessions`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RetargetSessionsResult {
    /// Labels of the sessions re-pointed; `default` for the shared default.
    pub retargeted: Vec<String>,
    /// Labels of the sessions cleared; `default` for the shared default.
    pub cleared: Vec<String>,
    /// Repo-relative session files that could not be parsed. Left in place
    /// and reported: a removal cannot prove they do not name `from`.
    pub unreadable: Vec<String>,
}

// -- resolve-references ------------------------------------------------------

/// Args for `resolve-references`. Resolves the consumer feature's derived
/// `references:` index (see spec 030) against the `.ductus/config.toml`
/// `[services]` registry, reading each linked spec's live `status` from its local
/// checkout. Takes only the consumer feature; the repo root is supplied by
/// the runtime.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ResolveReferencesArgs {
    /// Consumer feature directory name under the spec root whose `references:`
    /// index is resolved.
    #[arg(long)]
    pub feature: String,
}

/// Closed outcome enum for one resolved cross-service reference. Decided by
/// deterministic predicates — no prose is read for intent. Canonical in
/// `specs/030-cross-service-references/data-model.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ReferenceOutcome {
    /// Registered, checkout reachable, target spec resolves, `status` present
    /// and in the allowed set. `status` carries the linked lifecycle value.
    Ok,
    /// The reference's service is null (the href repo matched no `[services]`
    /// entry at harvest time, or the alias is no longer registered) — a plain
    /// navigational link; status not attempted.
    Unregistered,
    /// Registered, but the service's local `path` is missing or not a usable
    /// checkout. Informational unknown, never reported as broken.
    NotCheckedOut,
    /// Registered and reachable, but the target does not resolve: the spec is
    /// renamed / moved / deleted / mistyped upstream, or the link's `target`
    /// path (a wrong root segment, a mistyped file name) does not exist in the
    /// checkout, or its `spec` value leaves the checkout's spec root or its
    /// `target` leaves the checkout and is not read. A provable defect — an
    /// analyze finding.
    Broken,
    /// The target file exists but holds no readable `status`: no frontmatter,
    /// malformed YAML, missing or out-of-set `status`, or a link `target` that
    /// is another existing file, a scenario or a plan. Surfaced, never silent;
    /// the defect is upstream's.
    StatusUnreadable,
}

/// One resolution record: the input reference plus its classified outcome
/// and, on `ok`, the linked lifecycle status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ResolutionRecord {
    /// Matched registry alias, or `null` when the reference is `unregistered`.
    pub service: Option<String>,
    /// Target `NNN-slug` (the stable reference identity).
    pub spec: String,
    /// The link's path in the service's repo after the branch ref, carried
    /// from the index entry; absent when the link is the spec's own file or
    /// directory, so such a record serializes as it always has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Classified outcome.
    pub outcome: ReferenceOutcome,
    /// Linked lifecycle status; non-null only when `outcome` is `ok`.
    pub status: Option<String>,
}

/// One repo the `[services]` registry holds under two or more aliases, so a
/// link to it matches one alias silently.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DuplicateRepo {
    /// The normalized repo URL the aliases share.
    pub repo: String,
    /// The aliases registering it, sorted.
    pub aliases: Vec<String>,
}

/// Result for `resolve-references`: one record per entry in the consumer's
/// `references:` index, in index order, and the registry's duplicated repos,
/// inline up to `[artifacts] read-size-bytes` and in the file `lists-file`
/// names past it (`BE-PAYLOAD-001`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ResolveReferencesResult {
    /// Resolution records in the consumer spec's `references:` order. Absent
    /// in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub references: Option<Vec<ResolutionRecord>>,
    /// Each repo registered under two or more aliases, by normalized URL,
    /// sorted; empty when none (spec 030). Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_repos: Option<Vec<DuplicateRepo>>,
    /// Entries in `references`, in either form.
    pub references_count: usize,
    /// Entries in `duplicate-repos`, in either form.
    pub duplicate_repos_count: usize,
    /// Where the two lists are: in this result, or, past the read size, in
    /// the file `lists-file` names (066 scenario
    /// `scope-results-have-a-bounded-size`).
    pub form: ListsForm,
    /// In the file form, the file holding both lists whole, from the project
    /// root: a JSON object with the keys `references` and `duplicate-repos`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
    /// Repo-relative path to the consumer spec file.
    pub path: String,
}

// -- resolve-constitutions ----------------------------------------------------

/// Args for `resolve-constitutions`. The registry is read from the project
/// config at the repo root, which the runtime supplies. There is no per-call
/// selection because a run either loads what the project declared or loads
/// nothing — a caller choosing a subset would be choosing which rules bind it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ResolveConstitutionsArgs {
    /// Resolve without measuring: no `[artifacts]` setting is read, so a
    /// malformed read size cannot halt the call, and no record carries a size.
    /// `/ductus` passes it, since it writes the imports block and uses no size
    /// (spec 055). Off by default, so `/{project}:target` measures.
    #[serde(default)]
    #[arg(long)]
    pub unmeasured: bool,
}

/// Closed outcome enum for one registered shared constitution (spec 055).
/// The two failure outcomes are distinct because the spec requires distinct
/// messages: an operator who cloned the wrong repository must not read the
/// same thing as one who cloned nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ConstitutionOutcome {
    /// `path` resolves to a directory holding `constitution.md`. The document
    /// is the caller's to read.
    Loaded,
    /// `path` does not resolve to a directory. The operator has not cloned the
    /// governance repository, or cloned it elsewhere. Never an error — ductus
    /// does not fetch, so an absent checkout is a state, not a failure.
    NotCheckedOut,
    /// `path` resolves, but holds no `constitution.md`. Distinct from the
    /// above: the checkout exists and is the wrong one, or the document moved.
    NoConstitutionDocument,
}

/// One registered constitution and how it resolved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ConstitutionRecord {
    /// Registry alias — the `[constitutions.<alias>]` key.
    pub alias: String,
    /// Canonical repository URL as recorded. Identity only; never fetched.
    pub repo: String,
    /// Local checkout location exactly as written in the config.
    pub path: String,
    /// Repo-relative path to the document; non-null only when `outcome` is
    /// `loaded`.
    pub document: Option<String>,
    /// The entry's optional `description` — what the source governs.
    ///
    /// Rendered in `/{project}:target`'s reports and `write-review`'s governance
    /// section, because an alias alone does not answer the question
    /// attributability asks: it is a config key someone chose, often a bare org
    /// name; `/ductus` names a source by its document path or alias without it.
    /// It is reported on a
    /// **skipped** entry too — the description comes from the config, not from
    /// the checkout, so it is available precisely when the document is not,
    /// which is the case where it helps most (spec 055, scenario
    /// `a-registered-source-is-named-with-its-description`).
    ///
    /// Normalized here, not at each renderer: internal whitespace is collapsed
    /// to single spaces, since TOML multi-line strings make an embedded newline
    /// reachable and every consumer is a single-line report, and truncated to
    /// `resolve_constitutions::DESCRIPTION_BUDGET` characters, so every surface
    /// gets the same bounded value.
    ///
    /// **Absent is absent, not empty.** An entry with no description — or one
    /// that is only whitespace — renders exactly as it does today, so a project
    /// that never writes one sees no change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Classified outcome.
    pub outcome: ConstitutionOutcome,
    /// The document's length on disk, in bytes (spec 055, scenario
    /// `target-reports-each-constitutions-size`). Present only on a `loaded`
    /// record whose document could be opened, and only from the primitive
    /// entry: `write-review` and `write-analysis` resolve without measuring.
    /// Absent means **not measured**, never under the limit — a `skipped`
    /// record never carries it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// Whether `bytes` is over the result's `threshold`; a document at it is
    /// not. Present exactly when `bytes` is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over_limit: Option<bool>,
    /// The runtime-worded warning for a document over the limit: the alias,
    /// the size, the limit, and the fix, a cut in the repository `repo`
    /// names. Present exactly when `over-limit` is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// Two or more aliases naming the same `path`. Warned and allowed — the
/// document is read once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DuplicateConstitutionPath {
    /// The shared `path` value.
    pub path: String,
    /// Aliases naming it, sorted.
    pub aliases: Vec<String>,
}

/// Result for `resolve-constitutions`: the registered shared constitutions
/// split into those that resolved and those that did not, in alias order.
///
/// The split is the `QUAL-CLAIM-001` shape. Empty `loaded` **and** empty
/// `skipped` means "none registered"; empty `loaded` with a non-empty
/// `skipped` means "registered and could not be read". A caller cannot
/// collapse those into one answer without dropping a field it was handed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ResolveConstitutionsResult {
    /// Entries that resolved to a readable document, in alias order.
    pub loaded: Vec<ConstitutionRecord>,
    /// Entries that did not, each carrying the outcome that says why.
    pub skipped: Vec<ConstitutionRecord>,
    /// Total entries considered — the denominator for `loaded`.
    pub examined: usize,
    /// Aliases sharing a checkout path, if any.
    pub duplicate_paths: Vec<DuplicateConstitutionPath>,
    /// The read size each `loaded` document was measured against —
    /// `[artifacts] read-size-bytes`, or the 50,000-byte default. Present
    /// only when `examined` is above 0, so a project with no registry reads
    /// no new key (spec 055, AC1), and never from the resolution
    /// `write-review` and `write-analysis` run, which measures nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<ReadSizeThreshold>,
    /// Every `loaded` record's parts (spec 087): each markdown file directly
    /// under `.ductus/docs/constitution/` in its checkout, in record order,
    /// then in `scenario_name_cmp` order, measured as the document is, and
    /// each directory or entry there that could not be listed, carrying no
    /// size. A `skipped` record has none. Present exactly when `threshold`
    /// is, and absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<ConstitutionPart>>,
    /// Records in `parts`, in either form. Present exactly when `threshold`
    /// is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts_count: Option<usize>,
    /// Where `parts` is: in this result, or past the read size in the file
    /// `lists-file` names. Present exactly when `threshold` is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<ListsForm>,
    /// In the file form, the file holding `parts` whole, from the project
    /// root: a JSON object with the key `parts`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

/// One part of a loaded shared constitution (spec 087), or a directory or
/// entry under its parts directory that could not be listed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ConstitutionPart {
    /// The alias of the record whose checkout holds it.
    pub alias: String,
    /// Its path, as the record's `document` is given: from the project root,
    /// through the registered `path`.
    pub path: String,
    /// Its length on disk. Absent when it could not be opened, is a symbolic
    /// link leaving its checkout, or is a directory or entry that could not
    /// be listed: *not measured*, never under the limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// Whether `bytes` is over `threshold`; a part at it is not. Present
    /// exactly when `bytes` is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over_limit: Option<bool>,
    /// The runtime's wording: the alias, the part, its size, the limit and
    /// the fix, a split in the repository the record's `repo` names. Present
    /// exactly when `over-limit` is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

// -- resolve-feature ----------------------------------------------------------

/// Args for `resolve-feature`. Scans the configured spec root and resolves
/// a user-supplied identifier to a feature directory — the deterministic
/// core of `/ductus:target`'s specs-dir scan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct ResolveFeatureArgs {
    /// Identifier to resolve: an exact feature directory name
    /// (`022-deterministic-runtime`), a feature number (`22` or `022` —
    /// both match the zero-padded `022-` prefix), or a partial slug
    /// substring (`deterministic`, matched case-insensitively). A branch
    /// identifier (`proj-1111`) matches the branch-scoped directories numbered
    /// under it, compared case-insensitively as a string.
    #[arg(long)]
    pub identifier: String,
    /// Optional scenario slug. When supplied and the feature resolves, the
    /// result's `scenario` block reports the scenario file's existence and
    /// its `section` frontmatter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub scenario: Option<String>,
}

/// Closed outcome enum for `resolve-feature`. Ambiguity and no-match are
/// **domain outcomes** (the host mediates the follow-up prompt), never
/// operational errors — per the scaffolding-primitives scenario's edge
/// cases ("choosing stays with the user through the host").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ResolveFeatureOutcome {
    /// Exactly one feature matched the identifier.
    Resolved,
    /// A partial identifier matched more than one feature; `candidates`
    /// carries the sorted matches for the host's disambiguation prompt.
    Ambiguous,
    /// No feature matched the identifier.
    NotFound,
}

/// Scenario detail attached to a `resolve-feature` result when the args
/// named a scenario slug and the feature resolved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ResolvedScenario {
    /// Scenario slug echoed from the args.
    pub slug: String,
    /// Repo-relative path of the scenario file (reported whether or not
    /// the file exists, so the host can offer to create it).
    pub path: String,
    /// Whether the scenario file exists on disk.
    pub exists: bool,
    /// Scenario frontmatter `section` field (falling back to the legacy
    /// pre-017 `spec-ref` field). Empty when the file is absent,
    /// unreadable, or carries neither — mirroring `dashboard`'s
    /// scenario-detail degradation.
    pub section: String,
}

/// Result for `resolve-feature`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ResolveFeatureResult {
    /// How the identifier resolved.
    pub outcome: ResolveFeatureOutcome,
    /// Resolved feature directory name; present only on `resolved`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature: Option<String>,
    /// Repo-relative feature directory path; present only on `resolved`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Spec frontmatter `status`; present on `resolved` when the feature's
    /// `spec.md` is readable (best-effort — a malformed spec degrades to
    /// an absent status rather than failing the resolution).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Sorted candidate directory names; populated on `ambiguous`, empty
    /// on the other outcomes.
    #[serde(default)]
    pub candidates: Vec<String>,
    /// Scenario detail; present when the args named a scenario slug and
    /// the outcome is `resolved`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario: Option<ResolvedScenario>,
    /// Each feature directory the identifier matches whose name is not UTF-8,
    /// named lossily and sorted: it has no spelling to open, so it is never a
    /// candidate or the resolved feature (022 task 79). Absent when there is
    /// none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unread: Vec<String>,
}

// -- create-feature -----------------------------------------------------------

/// Args for `create-feature`. Computes the next feature number, derives
/// the kebab-case slug from `title`, creates `{specs-root}/{NNN-slug}/`,
/// and copies the spec template into it — the deterministic scaffold step
/// of `/ductus:specify`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CreateFeatureArgs {
    /// Feature title. The directory slug is derived from it: lowercased,
    /// every run of non-ASCII-alphanumeric characters collapsed to a single
    /// hyphen, leading/trailing hyphens trimmed.
    #[arg(long)]
    pub title: String,
    /// Branch identifier, for branch-scoped creation (spec 051).
    ///
    /// Absent is the default and unchanged path: the feature takes the
    /// next sequential number. Present switches to the branch-scoped
    /// form, `<identifier>.<n>-<slug>`, where the counter runs within
    /// this identifier alone.
    ///
    /// (Written with angle brackets rather than braces because clap
    /// renders this doc comment as `--help` text and expands a
    /// brace-wrapped `n` there as a newline escape.)
    ///
    /// The value is an opaque operator-supplied token, not a number —
    /// trackers disagree (`PROJ-1111`, `1111-PROJ`) — and is sanitized by
    /// the same rule that derives a slug from a title, so the caller must
    /// echo the `identifier` this primitive returns rather than assume
    /// its input survived verbatim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub branch_id: Option<String>,
    /// The upstream spec this branch-scoped spec folds back into, written
    /// to its `folds-into:` frontmatter.
    ///
    /// Required with `branch-id`, and refused without it. A
    /// branch-scoped spec exists in order to be folded, so there is no
    /// way to create one that names no target: the number exists to keep
    /// the merge clean, and the target is what makes the spec actionable
    /// once it lands.
    ///
    /// Validated for *shape* only. The target normally lives on the
    /// upstream branch and is absent from the tree creating this spec, so
    /// requiring it to resolve would refuse the feature's normal case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub fold_into: Option<String>,
}

/// Result for `create-feature`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CreateFeatureResult {
    /// Whether the feature directory was created. `false` is the refusal
    /// domain outcome: the derived directory already existed and nothing
    /// was written (no overwrite path).
    pub created: bool,
    /// Feature directory name: `{NNN}-{slug}`, or `<identifier>.<n>-<slug>`
    /// when branch-scoped.
    pub feature: String,
    /// Repo-relative feature directory path.
    pub path: String,
    /// Repo-relative path of the spec template copied into the new
    /// directory; absent on the refusal outcome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// The **sanitized** branch identifier actually used; absent on a
    /// sequential creation.
    ///
    /// Returned because sanitization can change what the operator typed
    /// (`PROJ-1111` becomes `proj-1111`), and a transformation the
    /// operator never sees is one they discover from a directory name
    /// later. The calling command echoes this at its confirmation prompt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
}

// -- create-plan-artifacts -------------------------------------------------

/// Args for `create-plan-artifacts`. Copies the plan/tasks (and, on
/// request, data-model) templates into an existing feature directory —
/// the deterministic template-copy and existing-artifact-detection step
/// of `/ductus:plan` (the plan-side mirror of `create-feature`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CreatePlanArtifactsArgs {
    /// Feature directory name under the configured spec root.
    #[arg(long)]
    pub feature: String,
    /// Also copy the data-model template. Whether the feature introduces
    /// or modifies domain entities is the host's judgment, so
    /// `data-model.md` joins the copy set only on request. A pre-existing
    /// `data-model.md` is reported (`kept`) regardless, so the
    /// existing-artifact prompt always sees the full set.
    #[serde(default)]
    #[arg(long)]
    pub include_data_model: bool,
    /// Copy fresh templates over pre-existing artifacts — the "replace"
    /// branch of the existing-artifact prompt, passed only after the user
    /// confirms. Default `false`: pre-existing artifacts are never
    /// touched (`kept`).
    #[serde(default)]
    #[arg(long)]
    pub overwrite: bool,
}

/// Outcome for one plan artifact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PlanArtifactAction {
    /// The artifact was missing; the template was copied in.
    Created,
    /// The artifact pre-existed and was left untouched.
    Kept,
    /// The artifact pre-existed and the template was copied over it
    /// (`overwrite: true`).
    Replaced,
}

/// Per-artifact report entry for `create-plan-artifacts`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PlanArtifact {
    /// Artifact file name: `plan.md`, `tasks.md`, or `data-model.md`.
    pub file: String,
    /// Repo-relative artifact path.
    pub path: String,
    /// What happened to the artifact this call.
    pub action: PlanArtifactAction,
    /// Repo-relative path of the template copied in; absent on `kept`.
    /// No last-modified stamp accompanies `kept` entries — this result
    /// carries no wall-clock data, so the envelope stream stays
    /// deterministic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
}

/// Result for `create-plan-artifacts`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CreatePlanArtifactsResult {
    /// Repo-relative feature directory path.
    pub path: String,
    /// Per-artifact outcomes in canonical order (`plan.md`, `tasks.md`,
    /// `data-model.md`). A `data-model.md` that is neither requested nor
    /// on disk is omitted.
    pub artifacts: Vec<PlanArtifact>,
}

// -- check-owed-work (spec 084) ----------------------------------------------

/// Args for `check-owed-work`: one spec's owed work, or every `done` spec's. A call
/// names `feature` or sets `all`, never both and never neither, so a call that lost
/// its feature is refused rather than answered for the corpus. Read-only.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckOwedWorkArgs {
    /// Feature directory name under the configured spec root, whatever its status.
    /// Excludes `all`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
    /// Every `done` spec under the spec root, in place of one. Excludes `feature`.
    #[serde(default)]
    #[arg(long)]
    pub all: bool,
}

/// One unchecked box in a spec's `tasks.md`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct UncheckedBox {
    /// The box's line, trimmed.
    pub line: String,
    /// How many times the line occurs.
    pub count: usize,
}

/// One unticked acceptance criterion in a spec's `spec.md`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct UntickedCriterion {
    /// Its `AC<n>` label; absent when the criterion carries none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Its text, continuation lines folded in.
    pub text: String,
}

/// What one named spec owes: `check-owed-work`'s result for `feature`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct OwedWorkOfSpec {
    /// The spec read.
    pub feature: String,
    /// Whether it owes work: `unchecked-boxes-count` or `unticked-criteria-count`
    /// is not zero.
    pub owes: bool,
    /// Each unchecked box in `tasks.md`, under any heading, outside fenced blocks
    /// and HTML comments, sorted by the line's text. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unchecked_boxes: Option<Vec<UncheckedBox>>,
    /// Entries in `unchecked-boxes`, in either form.
    pub unchecked_boxes_count: usize,
    /// Each unticked acceptance criterion in `spec.md`, in document order. Absent
    /// in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unticked_criteria: Option<Vec<UntickedCriterion>>,
    /// Entries in `unticked-criteria`, in either form.
    pub unticked_criteria_count: usize,
}

/// One `done` spec that owes work, in the corpus form.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct OwedSpec {
    /// The spec's feature directory name.
    pub feature: String,
    /// Its unchecked boxes, as [`OwedWorkOfSpec`] lists them.
    pub unchecked_boxes: Vec<UncheckedBox>,
    /// Its unticked criteria, as [`OwedWorkOfSpec`] lists them.
    pub unticked_criteria: Vec<UntickedCriterion>,
}

/// Why the corpus form could not judge a spec.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OwedWorkSkipReason {
    /// Its `spec.md` is not tracked by git, as `derive-dependencies` skips one.
    Untracked,
    /// Its directory holds a link that leaves the project, so nothing under it
    /// was read.
    OutsideProject,
    /// Its directory holds no `spec.md`.
    NoSpecFile,
    /// Its `spec.md` frontmatter does not parse or carries no `status`, or its
    /// directory's name is not UTF-8, so `spec.md` has no spelling to open:
    /// whether it is `done` is unknown.
    StatusUnreadable,
    /// Its `spec.md` or `tasks.md` could not be read as UTF-8 text.
    Unreadable,
}

/// A spec the corpus form could not judge, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct OwedWorkSkip {
    /// The spec's feature directory name.
    pub feature: String,
    /// Why it was not judged.
    pub reason: OwedWorkSkipReason,
}

/// Every `done` spec's owed work: `check-owed-work`'s result under `all`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct OwedWorkOfCorpus {
    /// Each `done` spec that owes work, in corpus order. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub specs: Option<Vec<OwedSpec>>,
    /// Entries in `specs`, in either form.
    pub specs_count: usize,
    /// The `done` specs read whole, owing or not: a clean corpus reads as this
    /// many examined, never as silence.
    pub examined_count: usize,
    /// Each spec not judged, at any status, with why: never counted as owing
    /// nothing. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<OwedWorkSkip>>,
    /// Entries in `skipped`, in either form.
    pub skipped_count: usize,
}

/// Result of `check-owed-work`: one half, by the call's argument.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckOwedWorkResult {
    /// The named spec's owed work; absent under `all`.
    #[serde(flatten)]
    pub spec: Option<OwedWorkOfSpec>,
    /// Every `done` spec's; absent when a feature was named.
    #[serde(flatten)]
    pub corpus: Option<OwedWorkOfCorpus>,
    /// Where the half's lists are (`unchecked-boxes` and `unticked-criteria`; under
    /// `all`, `specs` and `skipped`): in this result, or past `[artifacts]
    /// read-size-bytes` in the file `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the project root:
    /// a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-unreviewed-code (spec 084) ----------------------------------------

/// Args for `check-unreviewed-code`: the code no review is going to read, as one
/// commit holds it. Read-only.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckUnreviewedCodeArgs {
    /// The commit to read, a sha or a ref. `HEAD` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub at: Option<String>,
    /// A sha or a ref: also run the check at each first-parent commit from `at`
    /// back to this one, which is left out, and count those reporting code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub since: Option<String>,
}

/// What unreviewed code does to a push: `[review] unreviewed-push`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum UnreviewedPushMode {
    /// The CLI exits 1 when code is reported or a subject was not examined. The
    /// mode when the key is absent.
    #[default]
    Block,
    /// The CLI prints the same report and exits 0.
    Warn,
}

/// What `check-unreviewed-code` could say at a commit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum UnreviewedState {
    /// Every subject was examined and none holds unreviewed code.
    #[default]
    None,
    /// Every subject was examined and at least one holds unreviewed code.
    Found,
    /// At least one subject could not be examined, whatever else was found.
    NotExamined,
}

/// A `done` spec's code no committed review covers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct UnreviewedDoneSpec {
    /// The spec's feature directory name, as the commit holds it.
    pub feature: String,
    /// The commit its review window starts after.
    pub window_start: String,
    /// Each code path the commit's tree holds that a commit in the window gave
    /// this spec and no `in-progress` spec, or that a staging spec folded into
    /// it below `done` brought. Sorted.
    pub paths: Vec<String>,
    /// Each such path the commit's tree no longer holds: a deletion is a
    /// change, with nothing left to read. Sorted.
    pub deleted: Vec<String>,
    /// The commits in the window that gave the spec a path listed here, or
    /// one no review can read, which `not-examined` names (spec 083, AC31).
    pub commits: usize,
}

/// The code no spec claims that no committed project review covers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct UnreviewedUnclaimed {
    /// The commit the project record's window starts after.
    pub window_start: String,
    /// What a project review reads: each code path the commit's tree holds that
    /// a commit in the window changed and no spec claims, and each path the
    /// project record leaves open or left unread. Sorted.
    pub paths: Vec<String>,
    /// Each code path such a commit changed that the commit's tree no longer
    /// holds. Sorted.
    pub deleted: Vec<String>,
    /// The commits in the window that left a code path to no spec.
    pub commits: usize,
}

/// A subject `check-unreviewed-code` could not examine, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct UnreviewedNotExamined {
    /// A spec's feature directory name, or `project` for the code no spec claims.
    pub subject: String,
    /// Why its window could not be placed or its record read, why a spec
    /// directory whose name is not UTF-8 was never opened, or which paths its
    /// window owes that no review can read (spec 083, AC31).
    pub reason: String,
}

/// A `[[review.exempt-paths]]` entry and the paths it left out of a result
/// (spec 081, AC16).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ExemptPathCount {
    /// The entry's `path`, as written.
    pub path: String,
    /// The paths it left out, each counted once, by the first entry in file
    /// order that names it; one commits' trees leave out differently is counted
    /// by the class or entry of the configuration the result ends at (the
    /// working tree's, or `at`'s) when that configuration also leaves it out,
    /// else by the first it was met under (spec 081, Edge Cases).
    pub count: usize,
}

/// Result of `check-unreviewed-code`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckUnreviewedCodeResult {
    /// The commit the check read.
    pub at: String,
    /// `[review] unreviewed-push`, read from the working tree's configuration.
    pub mode: UnreviewedPushMode,
    /// Whether code was found, none was, or a subject could not be examined.
    pub state: UnreviewedState,
    /// Each `done` spec holding unreviewed code, in corpus order. Absent in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_specs: Option<Vec<UnreviewedDoneSpec>>,
    /// Entries in `done-specs`, in either form.
    pub done_specs_count: usize,
    /// The code no spec claims; absent when there is none, when the project
    /// subject was not examined, and in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unclaimed: Option<UnreviewedUnclaimed>,
    /// Entries in `unclaimed`'s `paths` and `deleted`, in either form.
    pub unclaimed_path_count: usize,
    /// Each subject that could not be examined. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_examined: Option<Vec<UnreviewedNotExamined>>,
    /// Entries in `not-examined`, in either form.
    pub not_examined_count: usize,
    /// The subjects examined: each `done` spec whose window was placed, and the
    /// project when its window was.
    pub examined_count: usize,
    /// Every path reported, `deleted` ones among them, over all subjects.
    pub reported_path_count: usize,
    /// The paths a subject's window changed, or a fold into it brought, that the
    /// check left out of the code it reports because the installer writes them
    /// with `update` strategy and `[pinned] files` does not list them, each
    /// judged by the configuration of the commit that changed or brought it
    /// (spec 081, AC15). Each is counted once: one those configurations leave
    /// out differently is counted here when `at`'s configuration holds it
    /// installer-written, under an `exempt-paths` entry when `at`'s exempts it,
    /// and else as it was first met (spec 081, Edge Cases).
    pub installed_path_count: usize,
    /// Each `[[review.exempt-paths]]` entry that left such a path out, with how
    /// many (spec 081, AC16): the entries of `at`'s configuration in file
    /// order, then any only an earlier commit's held. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exempt_paths: Option<Vec<ExemptPathCount>>,
    /// Entries in `exempt-paths`, in either form.
    pub exempt_paths_count: usize,
    /// With `since`: the first-parent commits walked, from `at` back to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commits_walked: Option<usize>,
    /// With `since`: those of them at which the check's state is `found`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commits_reporting: Option<usize>,
    /// With `since`: those at which its state is `not-examined`, which
    /// `commits-reporting` does not count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commits_not_examined: Option<usize>,
    /// Where `done-specs`, `unclaimed`, `not-examined` and `exempt-paths` are:
    /// in this result, or past `[artifacts] read-size-bytes` in the file
    /// `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding them whole, from the project root: a
    /// JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-audit-records (spec 085) ------------------------------------------

/// Args for `check-audit-records`: none. Its subject is the corpus under the
/// configured spec root. Read-only.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckAuditRecordsArgs {}

/// One of the two audit records a `done` spec carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AuditRecordKind {
    /// The review record, in `review.md`.
    Review,
    /// The analyze record, in `analysis.md`.
    Analyze,
}

/// What `check-audit-records` made of `.ductus/audit-record-baseline.txt`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AuditBaselineState {
    /// The file is not there: every mark is zero.
    Absent,
    /// The file was read and every known key's value is a whole number.
    Read,
    /// A known key's value is not a whole number: the marks before it stand,
    /// and the rest are zero.
    Malformed,
    /// The file exists and could not be read as UTF-8 text: every mark is zero.
    Unreadable,
    /// The path is a link leaving the project, never read: every mark is zero.
    OutsideProject,
}

/// The baseline file and its state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AuditBaseline {
    /// Its path from the project root.
    pub path: String,
    /// What reading it found.
    pub state: AuditBaselineState,
}

/// One record's never-run set: the `done` specs without that record, held
/// against its committed mark.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AuditExemptSet {
    /// The record the set lacks.
    pub record: AuditRecordKind,
    /// Its key in the baseline file: `review-exempt` or `analyze-exempt`.
    pub key: String,
    /// The `done` specs without the record.
    pub count: usize,
    /// The baseline's mark for it, zero when the file is absent or omits the key.
    pub mark: usize,
    /// Whether `count` is above `mark`.
    pub over: bool,
}

/// What a `check-audit-records` finding is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AuditRecordFindingKind {
    /// A feature directory that is, or holds, a link leaving the project.
    OutsideProject,
    /// A `spec.md` that cannot be read, or whose frontmatter does not parse or
    /// names no `status`, or a feature directory whose name is not UTF-8, so its
    /// `spec.md` has no spelling to open.
    SpecUnreadable,
    /// A `done` spec's record that exists and does not load.
    RecordUnreadable,
    /// A present record whose `last-run` is null, absent or blank.
    NoLastRun,
    /// A present record with no `blocking` key, or whose key could not be read.
    NoBlocking,
    /// A present record carrying `blocking: true`.
    Blocking,
    /// A known baseline key whose value is not a whole number.
    BaselineMalformed,
    /// A baseline file that exists and cannot be read.
    BaselineUnreadable,
    /// A baseline path that is a link leaving the project.
    BaselineOutsideProject,
    /// A `done` spec in an exempt set that is over its mark.
    ExemptOverMark,
}

/// One finding, on the file it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AuditRecordFinding {
    /// What it is about.
    pub kind: AuditRecordFindingKind,
    /// The file or directory it is on, from the project root.
    pub path: String,
    /// What is wrong and the command that fixes it.
    pub message: String,
}

/// Why `check-audit-records` did not examine a feature directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AuditRecordSkipReason {
    /// Its `spec.md` is not tracked by git.
    Untracked,
    /// It holds no `spec.md`.
    NoSpecFile,
}

/// A feature directory not examined, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AuditRecordSkip {
    /// The feature directory name.
    pub feature: String,
    /// Why it was not examined.
    pub reason: AuditRecordSkipReason,
}

/// Result of `check-audit-records`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckAuditRecordsResult {
    /// The spec root walked, from the project root.
    pub specs_root: String,
    /// Specs whose `spec.md` frontmatter was read, whatever their status.
    pub examined_count: usize,
    /// Of those, the specs at `status: done`, whose records were read.
    pub done_count: usize,
    /// Entries in `skipped`, in either form.
    pub skipped_count: usize,
    /// Entries in `findings`, in either form.
    pub findings_count: usize,
    /// The baseline file and its state.
    pub baseline: AuditBaseline,
    /// The review record's never-run set, then the analyze record's.
    pub exempt: Vec<AuditExemptSet>,
    /// Each finding: the walk's in corpus order, then the baseline's, then one
    /// per spec in an exempt set over its mark. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<Vec<AuditRecordFinding>>,
    /// Each feature directory not examined. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<AuditRecordSkip>>,
    /// The `done` specs with no `review.md`, in corpus order. Absent in the file
    /// form; its count is the review set's `count`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_exempt_specs: Option<Vec<String>>,
    /// The `done` specs with no `analysis.md`, in corpus order. Absent in the
    /// file form; its count is the analyze set's `count`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analyze_exempt_specs: Option<Vec<String>>,
    /// Where the four lists are: in this result, or past `[artifacts]
    /// read-size-bytes` in the file `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding them whole, from the project root: a
    /// JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- backfill-section-digest (spec 088) --------------------------------------

/// Args for `backfill-section-digest`: the pinned files, which it leaves
/// untouched. Its subject is the corpus under the configured spec root.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct BackfillSectionDigestArgs {
    /// Paths from the project root the project pins, its `.ductus/config.toml`
    /// `[pinned] files`, which the caller reads and passes, as it does to
    /// `apply-manifest`: a record named here is reported and left untouched.
    #[serde(default)]
    #[arg(long = "pinned")]
    pub pinned: Vec<String>,
}

/// One record `backfill-section-digest` wrote.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct BackfilledRecord {
    /// The feature directory's name.
    pub feature: String,
    /// The `status:` value of the `spec.md` text whose digests the record
    /// matched, the one written: as it stands or another lifecycle status.
    /// Absent when `spec.md` names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matched_at: Option<String>,
}

/// One record `backfill-section-digest` could not read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct UnreadableAnalysisRecord {
    /// The feature directory's name.
    pub feature: String,
    /// Why it could not be read or parsed.
    pub reason: String,
}

/// Result for `backfill-section-digest` (spec 088, AC3).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct BackfillSectionDigestResult {
    /// The spec root walked, from the project root.
    pub specs_root: String,
    /// The feature directories holding an `analysis.md`.
    pub examined: usize,
    /// Entries in `written`, in either form.
    pub written_count: usize,
    /// Each record that gained `section-digest`, in corpus order. Absent in
    /// the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written: Option<Vec<BackfilledRecord>>,
    /// Entries in `unmatched`, in either form.
    pub unmatched_count: usize,
    /// Each record whose design subjects match at no status, left untouched;
    /// it gains the digest at its spec's next analysis. Absent in the file
    /// form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unmatched: Option<Vec<String>>,
    /// Records already carrying `section-digest`, left as they are.
    pub has_section_digest: usize,
    /// Records whose design subjects hold no section, so nothing to write.
    pub no_design_subject: usize,
    /// Entries in `pinned`, in either form.
    pub pinned_count: usize,
    /// Each record `pinned` named, left untouched. Absent when none is, and in
    /// the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned: Option<Vec<String>>,
    /// Entries in `unreadable`, in either form.
    pub unreadable_count: usize,
    /// Each record that could not be read or parsed, left untouched, then each
    /// feature directory whose name is not UTF-8, named lossily, since whether it
    /// holds a record is unknown. Absent when none is, and in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreadable: Option<Vec<UnreadableAnalysisRecord>>,
    /// Entries in `refused`, in either form.
    pub refused_count: usize,
    /// Each record another writer changed between this call's read and its
    /// write, left as that writer made it; run again. Absent when none is, and
    /// in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<Vec<String>>,
    /// Where the lists are: in this result, or past `[artifacts]
    /// read-size-bytes` in the file `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding them whole, from the project root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- measure-reopenings (spec 079) -------------------------------------------

/// Args for `measure-reopenings`: whether reopenings stayed within the bound on
/// review and analysis runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct MeasureReopeningsArgs {
    /// Which closings count: a date, `2026-10-01` or an ISO-8601 UTC timestamp, by
    /// the closing commit's author date, or a ref, for the closings `at` reaches
    /// and it does not. The last 30 days when absent.
    #[serde(default)]
    #[arg(long)]
    pub since: Option<String>,
    /// The ref to measure at. `HEAD` when absent.
    #[serde(default)]
    #[arg(long)]
    pub at: Option<String>,
}

/// What a measurement could say. Each case the count cannot speak to is its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ReopeningState {
    /// At least one reopening closed in the window.
    Measured,
    /// The history is too shallow to hold its status commits.
    ShallowHistory,
    /// No reopening closed in the window.
    #[default]
    NothingToCompare,
    /// `dashboard` only: the measurement failed, for the block's `reason`.
    NotMeasured,
}

/// Why a closed reopening could not be counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum NotCountedReason {
    /// No `last-run` in `review.md` or `analysis.md` is new inside it.
    NoRecordedRun,
    /// A record inside it does not parse, so a run's findings are unknown.
    RecordUnparseable,
    /// The status reached `done` with no `in-progress` commit to start from, as a
    /// reopening squashed into one commit does.
    NoInProgressCommit,
}

/// One closed reopening that could be counted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct Reopening {
    /// Feature directory name.
    pub feature: String,
    /// The commit the reopening started at: where the spec left `done` or, never
    /// `done`, first entered `in-progress`.
    pub start: String,
    /// The commit that made the spec `done`.
    pub end: String,
    /// Distinct `last-run` values in `review.md` inside it.
    pub reviews: usize,
    /// Distinct `last-run` values in `analysis.md` inside it.
    pub analyses: usize,
    /// A second or later run of a kind followed a run that left no gating finding.
    pub over_bound: bool,
    /// A commit inside it that touched the spec's directory, its start and closing
    /// commit among them, left `tasks.md` holding an unchecked box or `spec.md` an
    /// unticked criterion (spec 084, AC16). A box added and ticked in one commit
    /// shows none, and so does a file that cannot be read.
    pub held_owed_work: bool,
    /// Stored decisions and waivers stamped with one of its runs' times that a person
    /// recorded; a decline with no reason stores nothing, so it counts as none, and a
    /// decision another spec's record already held counts in that record alone.
    pub decisions_by_person: usize,
    /// That count per run, oldest first within each record (spec 079, AC32).
    pub run_decisions: Vec<RunDecisions>,
}

/// How many decisions one run of a reopening recorded from a person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RunDecisions {
    /// The record the run wrote.
    pub record: DecisionRecord,
    /// The run's `last-run`.
    pub last_run: String,
    /// Stored decisions and waivers stamped with this run's time that a person recorded,
    /// less decisions another spec's record already held with the same key and outcome.
    pub decisions_by_person: usize,
    /// Other specs' records at the parents of the run's first write that the carry check
    /// could not read, so a decision one of them held counts here as new. Absent at
    /// zero, and counted only for a run that recorded a person's decision.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub records_unread: usize,
}

/// One closed reopening that could not be counted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct NotCountedReopening {
    /// Feature directory name.
    pub feature: String,
    /// The commit the reopening started at. Absent when no pass shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    /// The commit that made the spec `done`.
    pub end: String,
    /// Why it is not counted.
    pub reason: NotCountedReason,
    /// See [`Reopening::held_owed_work`]. Absent for `no-in-progress-commit`, which
    /// has no pass to read, so it is not judged (spec 084, AC16).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_owed_work: Option<bool>,
}

/// Result for `measure-reopenings`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct MeasureReopeningsResult {
    /// What the measurement could say.
    pub state: ReopeningState,
    /// The window's start as it was applied: a date, or a ref's full sha.
    pub since: String,
    /// Each closed reopening counted, by feature and then closing order. Absent
    /// in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reopenings: Option<Vec<Reopening>>,
    /// Each closed reopening not counted, in the same order. Absent in the file
    /// form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_counted: Option<Vec<NotCountedReopening>>,
    /// The `in-progress` specs with no unchecked task, read from the commit
    /// measured. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<Vec<String>>,
    /// Reopenings closed in the window, counted or not.
    pub closed_count: usize,
    /// Entries in `reopenings` over the bound, in either form.
    pub over_bound_count: usize,
    /// Entries in `not-counted`, in either form.
    pub not_counted_count: usize,
    /// Closed reopenings, in `reopenings` or `not-counted`, whose `held-owed-work`
    /// is false, in either form; a `no-in-progress-commit` one carries none and is
    /// outside it.
    pub never_owed_count: usize,
    /// Entries in `waiting`, in either form.
    pub waiting_count: usize,
    /// Review and analysis runs in `reopenings`, in either form.
    pub runs: usize,
    /// Where the lists are: in this result, or past the read size in the file
    /// `lists-file` names (066 scenario `scope-results-have-a-bounded-size`).
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the project root:
    /// a JSON object with their three keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

/// `measure-reopenings`' counts over its default window, as `dashboard` carries
/// them for `/{project}:status`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReopeningCounts {
    /// What the measurement could say.
    pub state: ReopeningState,
    /// The window's start. Absent when the measurement failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// See [`MeasureReopeningsResult::closed_count`].
    pub closed_count: usize,
    /// See [`MeasureReopeningsResult::over_bound_count`].
    pub over_bound_count: usize,
    /// See [`MeasureReopeningsResult::not_counted_count`].
    pub not_counted_count: usize,
    /// See [`MeasureReopeningsResult::never_owed_count`].
    pub never_owed_count: usize,
    /// See [`MeasureReopeningsResult::waiting_count`].
    pub waiting_count: usize,
    /// See [`MeasureReopeningsResult::runs`].
    pub runs: usize,
    /// Why the measurement failed, on `not-measured` only: its counts are zero
    /// because nothing was examined, not because nothing was found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `check-unreviewed-code`'s counts at `HEAD`, as `dashboard` carries them for
/// `/{project}:status` (spec 084).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct UnreviewedCodeCounts {
    /// The check's state, and `not-examined` when the check itself failed.
    pub state: UnreviewedState,
    /// `done` specs holding code no committed review covers.
    pub done_spec_count: usize,
    /// Every path reported, `deleted` ones among them.
    pub path_count: usize,
    /// Of those, the paths of code no spec claims.
    pub unclaimed_path_count: usize,
    /// On `not-examined` only: each subject not examined with why, or the
    /// check's error when it failed, whose counts are then zero because nothing
    /// was examined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

// -- check-review-gate -------------------------------------------------------

/// Args for `check-review-gate`. Evaluates `/ductus:implement`'s pre-done
/// review gate for one feature: its checks in the order this primitive's
/// description states (first failing check wins).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckReviewGateArgs {
    /// Feature directory name under the configured spec root.
    #[arg(long)]
    pub feature: String,
}

/// First failing check of the pre-done review gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewGateBlock {
    /// The spec is already at `status: done`, so this gate has no
    /// `in-progress → done` transition to authorize.
    ///
    /// Ordered before every other check, because every other check presumes a
    /// pending transition. It is deliberately **not** `passed: true`: a gate
    /// reporting "passed" for a spec it did not examine is the
    /// `QUAL-CLAIM-001` conflation the rest of this enum exists to prevent,
    /// and a caller could read it as authorization to transition a spec that
    /// is already transitioned.
    ///
    /// It closes a defect [`Self::AnalyzeStale`] introduced: the completing
    /// `set-status` rewrites `spec.md`, one of the analyze record's subjects,
    /// so a spec's analysis is stale the moment it reaches `done`. Without
    /// this check, re-running the completion gate on finished work reported a
    /// stale analysis and directed the operator to re-run it — advice that
    /// then appeared to work, which is worse than advice that plainly fails.
    AlreadyDone,
    /// The feature directory's markdown files failed `markdownlint-cli2`
    /// (violations, or a non-zero exit the parser could not attribute).
    MarkdownLint,
    /// The spec body's `## Open Questions` holds an unresolved question,
    /// counted by `read-spec`'s parser (066 AC7). Only `draft` tolerates one,
    /// so no record, deferral or waiver releases it: `check-artifacts`'
    /// `spec-integrity` finding reached the gate only through `analysis.md`,
    /// whose `blocking` a deferral of that finding to another spec's work
    /// clears. Ordered ahead of [`Self::ScenarioOpenQuestions`], since a
    /// question in the body is the more upstream defect (spec 046).
    SpecOpenQuestions,
    /// One or more of the feature's scenarios carry unresolved open
    /// questions. Ordered before the `review:` checks: an unresolved design
    /// question is more upstream than a missing review, so surfacing it
    /// first avoids sending a contributor to review a design that is about
    /// to change (spec 046).
    ScenarioOpenQuestions,
    /// `tasks.md` holds an unchecked box, under any heading, outside a fence or a
    /// comment: `done` says the work is complete, and a box on a `done` spec is what
    /// reopens one, so the two cannot both stand (spec 079).
    UncheckedTask,
    /// `spec.md` holds an unticked acceptance criterion: only a review ticks a
    /// criterion, judging it against the code, so the gate judges none and holds
    /// `done` while one stands (spec 066).
    UntickedCriterion,
    /// The spec declares `cross-spec-impact` entries that are not yet
    /// discharged — the affected spec does not link back to this one — or
    /// that name no feature directory, or that name the declaring spec
    /// itself (spec 050).
    ///
    /// Ordered ahead of the `review:` checks, beside the scenario questions:
    /// the spec carries an obligation nobody has discharged, which makes
    /// asking whether its review is fresh beside the point.
    ///
    /// A declared `folds-into` has no variant here, and the contrast is the
    /// reason this one blocks. A pending fold never holds `done` (spec 051
    /// scenario `a-pending-fold-never-holds-done`): `check-unfolded-specs`
    /// and the pipeline view carry the owed fold past the transition. Nothing
    /// carries an undischarged impact past it but this gate, so a missing
    /// target blocks too — see `check_review_gate::cross_spec_impact_block`.
    UndischargedCrossSpecImpact,
    /// The spec has no completed review: `review.md` is absent, or its
    /// `last-run` is missing or null.
    ///
    /// The absent **file** is the never-reviewed state (spec 057).
    NotReviewed,
    /// The record artifact exists but its frontmatter could not be read or
    /// parsed, so whether a review ran is **undeterminable**.
    ///
    /// Distinct from [`Self::NotReviewed`] on purpose. Absence is an answer —
    /// every run writes its artifact, so no artifact means no run — while a
    /// file that will not parse says nothing at all. Reporting the second as
    /// the first would claim a fact the artifact never supplied, and would send
    /// the operator to run a review that has very possibly already happened.
    /// It blocks either way: the gate cannot confirm what it cannot read.
    RecordUnreadable,
    /// The last review left blocking MUST violations
    /// (`review.blocking: true`).
    MustViolations,
    /// The spec has no completed analysis: `analysis.md` is absent, or its
    /// `last-run` is missing or null — the absent file being the never-run
    /// state since spec 057, as it is for [`Self::NotReviewed`].
    ///
    /// Ordered after every `review:` check because the pipeline is
    /// `review → analyze → done`: a spec that has not been reviewed has not
    /// reached the point where analysis is the next thing owed, and sending
    /// a contributor to analyze a spec whose review is missing or failing
    /// would name the later gate for an earlier defect.
    ///
    /// This check exists because its absence was reached in practice: on
    /// 2026-09-05 two specs were advanced to `done` on the review gate
    /// alone, and one of them was released to crates.io — irreversibly —
    /// before anything noticed, because nothing could. Analyze left no
    /// trace, so a spec that had passed both gates and one that had passed
    /// only the first were identical on disk.
    NotAnalyzed,
    /// `analysis.md` exists but its frontmatter could not be read or parsed.
    /// The analyze half of [`Self::RecordUnreadable`], and undeterminable for
    /// the same reason.
    AnalyzeRecordUnreadable,
    /// The last analysis left findings in the hard-fail or blocking tier
    /// (`analyze.blocking: true`).
    ///
    /// Advisory findings are deliberately not a gate here — see
    /// [`AnalyzeBlock::advisory`] for why this does not mirror the review
    /// gate's treatment of an outstanding SHOULD.
    AnalyzeFindings,
    /// The analysis is **stale**: a `.md` artifact under the feature no longer
    /// matches the digest [`AnalyzeBlock::analyzed_digest`] recorded of it, so
    /// the verdict describes a corpus that no longer exists. The comparison is
    /// of content, not commits — `analyzed_against` is provenance and moving
    /// `HEAD` over content the analysis already read does not stale it.
    ///
    /// Ordered after [`Self::NotAnalyzed`] and [`Self::AnalyzeFindings`],
    /// because it is the weakest of the three claims — the others say the
    /// analysis is missing or failing, this one says a passing analysis is out of
    /// date.
    ///
    /// It closes the hole that `review → fix → done` left open. The presence
    /// check asks only whether `last-run` is *set*, so an operator who ran
    /// `/{project}:analyze`, then resolved MUST violations, then completed the
    /// spec passed the gate on an analysis from before the fixes. Spec 047's
    /// `analyze-record-freshness` scenario states the subject set and its
    /// exclusions.
    AnalyzeStale,
    /// The analysis is current and passing, but its record names a loaded rule in
    /// `unjudged-rules` (spec 082): a rule no run has judged over these artifacts,
    /// so an obligation nobody has verified. Ordered after [`Self::AnalyzeStale`]
    /// because a stale record is re-run before what it lists means anything. Since
    /// verdicts are reused, the re-run judges only the listed rules. A record with
    /// no `unjudged-rules` field, written before spec 082, blocks on nothing here.
    UnjudgedRules,
    /// `review.md` or `analysis.md` carries no `dispositions:` map: the record
    /// was written before findings were dispositioned (spec 058), and its
    /// run's findings may sit in the inbox unrouted. Absence is not zero, so
    /// the command that wrote the record is re-run. There is deliberately no
    /// grandfather clause, for the reason the analyze record has none: the
    /// record is always writable at the moment a spec is being completed.
    RecordPredatesDispositions,
    /// An outstanding gating finding no earlier check caught: in practice a
    /// review SHOULD neither waived nor released by its deferral (spec 076),
    /// ahead of the analyze checks, or an analyze count after them.
    /// Only gating findings hold `done` (spec 058,
    /// `findings-cost-in-proportion-to-risk`); the `dispositions:` maps'
    /// `undispositioned` counts of advisory findings and observations are
    /// recorded and never block. The name predates that narrowing and is kept
    /// as the result's wire value.
    UndispositionedFindings,
    /// `review.md` counts more fix rounds that needed a re-read and have none
    /// finished (`not-re-read`) than waivers with a reason in `round-waivers`
    /// (spec 078). Ordered after the review's findings: it says a fix made during
    /// the review was not checked, which matters only once the review itself holds
    /// nothing. A record without the loop fields passes, with guidance saying so.
    FixRoundNotReRead,
    /// The record still carries `fix-rounds-open`: a review's first
    /// `write-review` marked its fix-round loop open and its last never ran, so
    /// the run was cut off with fixes that may be unread (spec 079, AC14). A
    /// record with no mark, an older one or one from `ductus exec`, is
    /// unaffected.
    FixRoundLoopOpen,
    /// `compute-review-scope` reads `review-owed`: the spec's code changed since
    /// the last review, its record holds what only a review clears, a criterion
    /// no review judged met stands (specs 066, 079 and 081), or a rule file or
    /// rule its last review ran with disabled is judged again since (spec 025,
    /// AC23).
    /// A changed scenario or data model owes an analysis, not a review. Ordered
    /// after every other review check and ahead of the analyze checks, since
    /// `review.md` is one of an analysis's subjects, so an analysis run before an
    /// owed review is stale when that review writes, and the reopening takes two.
    ReviewOwed,
}

/// The freshness of a durable record — `review:` or `analyze:` — against the
/// artifacts it says it examined, computed by
/// [`crate::primitives::analyze_subjects::freshness_of`].
///
/// One type and one computation for both records, differing only in which
/// files are the subject: a review's are its durable contracts
/// (`scenarios/*.md`, `data-model.md`), an analysis's are every `.md` under
/// the feature. Both compare **content** — the digest the run recorded of what
/// it read — rather than a commit range, so the answer does not depend on what
/// happens to be committed when the question is asked. The completion gate
/// reads only the analyze record's freshness; the review record's feeds
/// `compute-review-scope`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case", tag = "state")]
pub enum RecordFreshness {
    /// No block, or its `last-run` is null: the spec has never completed a
    /// run of the command that owns this record.
    NeverRun,
    /// The record describes the compared tree: every subject-set artifact's
    /// digest matches the one the run recorded.
    Current {
        /// The recorded `last-run` timestamp.
        last_run: String,
        /// The recorded sha the run compared against: `analyzed-against`
        /// for the analyze record, `reviewed-against` for the review record.
        analyzed_against: String,
    },
    /// One or more subject-set artifacts' digests differ from the recorded
    /// ones.
    Stale {
        /// The recorded `last-run` timestamp.
        last_run: String,
        /// The recorded sha the run compared against: `analyzed-against`
        /// for the analyze record, `reviewed-against` for the review record.
        analyzed_against: String,
        /// Repo-relative paths that changed, sorted, and each recorded digest
        /// key no longer on disk; at most three are rendered by the callers,
        /// with a count for the remainder.
        ///
        /// Absent from a result whose lists went to a file past the read size
        /// (066 scenario `freshness-results-have-a-bounded-size`): a computed
        /// `Stale` always holds at least one path, so an empty one is never a
        /// short complete list, and the result's `analyze-stale-paths-count`
        /// says how many the file holds.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        paths: Vec<String>,
    },
    /// Freshness could not be determined: the record carries no digest, so
    /// what it examined is unknown (a record written before digests were
    /// recorded), or it does not parse, so what it recorded is unknown (an
    /// analysis record `write-review`'s `analyze` row could not read).
    ///
    /// A distinct state rather than a fold into [`Self::Current`]: reporting
    /// "could not check" as "checked and clean" is the `QUAL-CLAIM-001`
    /// conflation the whole record exists to prevent.
    Undeterminable {
        /// Why the comparison could not run, for the operator's line.
        reason: String,
    },
}

/// [`RecordFreshness::Undeterminable`], not `Current` or `NeverRun`.
///
/// A defaulted value is one nobody computed, and both of the other arms are
/// substantive claims — that a record is current, or that none exists. Either
/// would let a result deserialized without the field assert something about a
/// spec it never looked at, which is the conflation this enum's fourth arm
/// exists to keep out of the record.
impl Default for RecordFreshness {
    fn default() -> Self {
        Self::Undeterminable {
            reason: "not computed".to_string(),
        }
    }
}

/// Result for `check-review-gate`. A blocked gate is a domain outcome — the
/// host halts with `message` and does not propose the in-progress → done
/// transition; it is never an operational error. A configuration setting
/// `compute-review-scope` halts on, malformed, halts the gate with an error
/// naming it, not a block (spec 025, AC23). Inline up to `[artifacts]
/// read-size-bytes`, and past it with `violations`, `cross-spec-impact` and
/// `analyze-stale-paths` in the file `lists-file` names (spec 080, AC7).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckReviewGateResult {
    /// Whether the gate passes and the transition may be proposed.
    pub passed: bool,
    /// First failing check, in gate order; absent on pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked_by: Option<ReviewGateBlock>,
    /// The canonical blocked message for the failing check (the
    /// `blocked: …` text the primitive builds for that check, with the
    /// adopter's `[host] project` command namespace substituted); absent on
    /// pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Follow-up guidance accompanying the message — the
    /// resolve-or-waive options on `must-violations`; absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guidance: Option<String>,
    /// Markdown-lint violations backing a `markdown-lint` block; empty
    /// otherwise. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub violations: Option<Vec<MarkdownViolation>>,
    /// Entries in `violations`, in either form.
    pub violations_count: usize,
    /// Per-entry state of the spec's `cross-spec-impact:` declarations.
    ///
    /// A list rather than a boolean because partially discharged is the
    /// normal state of a multi-entry declaration, and rounding it to
    /// blocked-or-clear would hide which half is outstanding.
    ///
    /// Empty when the key is absent or empty — absence is never a finding —
    /// **and** when any gate check other than the cross-spec one blocked:
    /// this primitive stops at the first failing check, and only a passing
    /// verdict or the cross-spec block carries the examined entries. An
    /// empty list is therefore not proof of "no declarations"; `blocked_by`
    /// names the check that stopped the gate, and `passed` with an empty
    /// list means none were declared.
    ///
    /// Absent when empty, and in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cross_spec_impact: Option<Vec<CrossSpecImpactEntry>>,
    /// Entries in `cross-spec-impact`, in either form.
    pub cross_spec_impact_count: usize,
    /// The artifacts that changed since the passing analysis ran, sorted,
    /// when `blocked-by` is `analyze-stale`: the list the message shows the
    /// first three of (066 scenario `freshness-results-have-a-bounded-size`).
    ///
    /// Absent when empty, and in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analyze_stale_paths: Option<Vec<String>>,
    /// Entries in `analyze-stale-paths`, in either form.
    #[serde(default)]
    pub analyze_stale_paths_count: usize,
    /// Where `violations`, `cross-spec-impact` and `analyze-stale-paths` are:
    /// in this result, or past the read size in the file `lists-file` names.
    pub form: ListsForm,
    /// In the file form, the file holding the three lists whole, from the
    /// project root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

/// State of one `cross-spec-impact:` declaration at the pre-`done` gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum CrossSpecImpactState {
    /// The named spec links back to the declaring spec, from its own body
    /// or from a scenario under it. The obligation is met.
    ///
    /// Discharge keys on the reciprocal link rather than on the declaration
    /// being removed: a key an author deletes to unblock themselves
    /// enforces nothing.
    Discharged,
    /// The named spec exists and carries no link back. The obligation
    /// stands.
    Undischarged,
    /// The entry names no feature directory under the spec root.
    ///
    /// A finding rather than a silent pass: a declaration pointing nowhere
    /// is a typo the operator wants named, and treating it as discharged
    /// would let one letter disable the gate.
    TargetMissing,
    /// The entry names the declaring spec itself.
    ///
    /// Reported rather than trivially discharged — a spec cannot discharge
    /// an obligation to itself, and a self-entry is a typo. Kept distinct
    /// from [`Self::Undischarged`], whose remedy ("add the back-link") is
    /// the wrong advice here.
    SelfReference,
    /// The named spec's directory, `spec.md`, `scenarios/` or a scenario is a
    /// symbolic link that resolves outside the project, or a scenario's name
    /// is not UTF-8 and so has no spelling to contain.
    ///
    /// Reported with the link or that reason in the entry's `detail` and never
    /// read, so a
    /// file outside the project cannot decide the obligation either way
    /// (`BE-INPUT-004`). Nothing proved a back-link, so it holds `done` as
    /// [`Self::Undischarged`] does, but its remedy differs: the link is
    /// replaced by the file's content, not a signpost added.
    OutsideProject,
}

/// One `cross-spec-impact:` entry paired with the state the gate found it in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CrossSpecImpactEntry {
    /// The declared feature slug, verbatim as the frontmatter carries it.
    pub spec: String,
    /// What the gate found when it looked.
    pub state: CrossSpecImpactState,
    /// For `outside-project`, why: the link and where it resolves. Absent in
    /// every other state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

// -- append-question ---------------------------------------------------------

/// Args for `append-question`. Appends one question bullet to the target
/// artifact's `## Open Questions` section — `/ductus:amend`'s question-route
/// write, including the same-write status back-edge on spec targets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct AppendQuestionArgs {
    /// Feature directory name under the configured spec root.
    #[arg(long)]
    pub feature: String,
    /// Refined question text, appended as a `- {question}` bullet. Pass the
    /// question text only — the primitive renders the `- ` marker, and a
    /// caller-supplied leading marker is stripped before both the dedup
    /// comparison and the write, so a marked and an unmarked form of the same
    /// question are one entry. Single-line; embedded newlines are rejected
    /// (structure injection).
    #[arg(long)]
    pub question: String,
    /// Optional scenario slug: the target artifact becomes
    /// `scenarios/{slug}.md` instead of `spec.md`, and no status
    /// back-edge applies (scenarios have no status field).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub scenario: Option<String>,
}

/// Result for `append-question`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AppendQuestionResult {
    /// Repo-relative path of the target artifact.
    pub path: String,
    /// Whether the question was appended. `false` is the dedup domain
    /// outcome: an equivalent entry already exists and nothing was
    /// written.
    pub appended: bool,
    /// The existing entry that suppressed the append (normalized-
    /// whitespace, case-insensitive match); present only when deduped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_of: Option<String>,
    /// Whether the `## Open Questions` section had to be created.
    pub section_created: bool,
    /// Whether the same-write status back-edge fired: a spec target
    /// whose status was `clarified`, `planned`, `in-progress`, or `done`
    /// reverts to `draft` in the same atomic write as the append.
    pub status_reverted: bool,
    /// The status the back-edge reverted from; present only when
    /// `status-reverted` is `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_status: Option<String>,
}

// -- diff-cross-spec ---------------------------------------------------------

/// Args for `diff-cross-spec`. Computes `/ductus:implement`'s cross-spec
/// impact surface: the diff from the start of the spec's window to the
/// working tree, scoped to the spec root and filtered to paths outside the
/// feature's own directory that the spec's own work changed, as
/// `schema::descriptions::DIFF_CROSS_SPEC` states. `{specs-root}/inbox.md` is
/// excluded (spec 058).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct DiffCrossSpecArgs {
    /// Feature directory name under the configured spec root.
    #[arg(long)]
    pub feature: String,
}

/// Result for `diff-cross-spec`. Read-only but for the list file a result
/// past the read size names; a zero `cross-spec-count` is the no-impact
/// domain outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DiffCrossSpecResult {
    /// Where the window starts: the parent of the commit the spec's reopening
    /// started at, `HEAD` while that move is uncommitted, or the first commit touching
    /// the feature's spec dir when it has never been `in-progress`.
    pub window_base: String,
    /// Current HEAD commit.
    pub current_head: String,
    /// Paths under the spec root but outside the feature's own directory
    /// (sorted; `{specs-root}/inbox.md` is excluded — it holds what a person
    /// logs, which is no spec's impact) that differ from the window's start and
    /// that a commit belonging to the spec changed or that carry an uncommitted
    /// change, so sibling edits surface at the per-task summary and another
    /// spec's commit does not. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cross_spec_paths: Option<Vec<String>>,
    /// Where `cross-spec-paths` is: in this result, or, past the read size,
    /// in the file `lists-file` names (066 scenario
    /// `scope-results-have-a-bounded-size`).
    pub form: ListsForm,
    /// Entries in `cross-spec-paths`, in either form.
    pub cross_spec_count: usize,
    /// Entries in `unreadable`, in either form; absent when zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unreadable_count: usize,
    /// Each sibling path, as `cross-spec-paths` takes them, whose name is not
    /// UTF-8, by its lossy spelling, which no reader opens (spec 083, AC31). A path
    /// in a spec directory whose name is not UTF-8 is never this spec's, whatever
    /// its number. Sorted by the paths' bytes; absent when none, and in the file
    /// form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<String>,
    /// In the file form, the file holding `cross-spec-paths` whole, and `unreadable`
    /// when `unreadable-count` is above zero, from the project root: a JSON object
    /// with those keys, one entry per line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
    /// Next-step guidance, present only when the window cannot be placed:
    /// no commit touches the spec dir yet, or the history is too shallow to
    /// place its start. Without it the empty lists above would read as *"no cross-spec
    /// impact"* — a positive claim — when the truth is that there is no
    /// window to diff and the impact is **unknowable**. Its presence tells
    /// the caller to report the difference rather than the reassurance
    /// (scenario derive-boundary-uncommitted-spec-dir).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guidance: Option<String>,
}

/// Whether the project's inbox has a standing backlog, and whether it could
/// be examined at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum InboxState {
    /// The inbox exists and holds no items.
    Clean,
    /// The inbox exists and holds one or more items.
    Outstanding,
    /// There is no readable inbox at `{specs-root}/inbox.md`: no file, one
    /// that is not UTF-8, or one a link carries outside the project, which is
    /// never read.
    ///
    /// Deliberately not folded into [`Self::Clean`]: a project with no inbox
    /// has not been examined-and-found-empty, and rendering the two alike is
    /// the conflation the row exists to remove from the report's surface.
    NoFile,
}

/// The **standing** inbox — the todos a person has logged and nobody has
/// groomed.
///
/// Reported by `dashboard`, and rendered as the pipeline view's `Inbox:` line
/// by `render-status` and `ductus hook status` (spec 080); it moved to
/// `dashboard` from `write-review` and `diff-cross-spec` when findings
/// stopped reaching the inbox (spec 058), because a count of personal todos
/// has no bearing on the spec a review or implementation run is working on.
/// **It is a notice, never a gate** — gating on it would make logging a todo
/// expensive, and the honest choice between a growing list and a silent one
/// would then push toward silence (§brownfield-inbox).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct InboxStanding {
    /// The inbox's state. With [`Self::oldest`], the pipeline view renders one of
    /// four rows: outstanding with a date, outstanding with age
    /// undeterminable, clean, or no file.
    pub state: InboxState,
    /// Items outstanding now; `0` for both `clean` and `no-file`, which
    /// `state` is what distinguishes.
    pub outstanding: u32,
    /// `YYYY-MM-DD` (UTC) of the oldest surviving item, from `git blame` over
    /// the inbox — content-based, so the atomic whole-file rewrites
    /// `append-inbox` and `remove-inbox-item` perform do not reset a surviving
    /// line's date.
    ///
    /// Absent when it could not be determined: a file not yet committed, every
    /// item uncommitted, a surviving item behind a shallow clone's cut (it
    /// may be the oldest), or any other blame failure. An uncommitted item
    /// alone never makes it absent, being newer than every committed one.
    /// **Undeterminable, not today** — the count still renders, and a caller
    /// reports the age as unknown rather than dropping it or defaulting it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest: Option<String>,
    /// Repo-relative path the state describes, so a `no-file` row can name
    /// what it looked for.
    pub path: String,
}

// -- append-inbox --------------------------------------------------------------

/// Args for `append-inbox`. Appends one `- [ ] {text}` bullet to
/// `{specs-root}/inbox.md`, creating the file when missing. The surface
/// behind `/ductus:log`, the inbox's only producer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct AppendInboxArgs {
    /// Single-line bullet text, appended as `- [ ] {text}`. Pass the item
    /// content only — the primitive renders the marker, and a caller-supplied
    /// leading marker is stripped so it cannot double. Embedded newlines are
    /// rejected (structure injection into inbox.md), and so is text that opens
    /// an HTML comment (`<!--` outside backticks) it does not close on the line.
    #[arg(long)]
    pub text: String,
}

/// Result for `append-inbox`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct AppendInboxResult {
    /// Repo-relative path of the inbox file.
    pub path: String,
    /// Whether the inbox file was created by this invocation.
    pub created: bool,
    /// Total real (comment/fence-aware) inbox bullets after this call — the
    /// count `/ductus:log` reports without hand-counting.
    pub item_count: u32,
}

// -- remove-inbox-item ---------------------------------------------------------

/// Args for `remove-inbox-item`. Removes the first bullet from
/// `{specs-root}/inbox.md` whose text matches `item`. The complement of
/// `append-inbox`; the deterministic surface behind `/ductus:groom`'s per-item
/// inbox removal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct RemoveInboxItemArgs {
    /// The bullet text to remove: the first inbox bullet whose text (after
    /// the `- ` marker and an optional `[ ]`/`[x]` checkbox are stripped),
    /// trimmed, equals this value is removed. Single-line; embedded newlines
    /// are rejected.
    #[arg(long)]
    pub item: String,
}

/// Result for `remove-inbox-item`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RemoveInboxItemResult {
    /// Repo-relative path of the inbox file.
    pub path: String,
    /// Whether a matching bullet was found and removed. A no-match (or a
    /// missing inbox file) is a clean domain outcome, not an error.
    pub removed: bool,
    /// Number of bullet items remaining in the inbox after the operation.
    pub remaining_count: u32,
}

// -- register-service ----------------------------------------------------------

/// Args for `register-service`: one `[services.<alias>]` table to add to the
/// project config, `/{project}:link`'s **Additive write** (spec 030, scenario
/// `registration-writes-through-a-primitive`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct RegisterServiceArgs {
    /// The service's alias, the `<alias>` of `[services.<alias>]`: a bare
    /// TOML key (letters, digits, `-` and `_`) the registry does not hold.
    #[arg(long)]
    pub alias: String,
    /// The canonical repository URL, a scheme, `://` and a host, recorded
    /// verbatim and never fetched.
    #[arg(long)]
    pub repo: String,
    /// The local checkout, relative to the project root or absolute,
    /// recorded verbatim; one that resolves to no directory is warned of.
    #[arg(long)]
    pub path: String,
    /// An optional one-line note on the service's purpose; an empty one
    /// writes none.
    #[arg(long)]
    #[serde(default)]
    pub description: Option<String>,
}

/// Result for `register-service`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RegisterServiceResult {
    /// Project-relative path of the config file written.
    pub path: String,
    /// Whether the call created the file.
    pub created: bool,
    /// The `[services.<alias>]` table as written, in the file's line endings.
    pub block: String,
    /// One sentence per warning, which never refuses the write: a repo
    /// another alias registers, and a path resolving to no directory.
    pub warnings: Vec<String>,
}

// -- check-artifacts -----------------------------------------------------------

/// Args for `check-artifacts`. Runs `/ductus:analyze`'s residual deterministic
/// check families against one feature (`--all` stays with the caller looping).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckArtifactsArgs {
    /// Feature directory name under the configured spec root.
    #[arg(long)]
    pub feature: String,
}

/// One deterministic artifact finding. What each family and tier means is
/// `schema::descriptions::CHECK_ARTIFACTS`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ArtifactFinding {
    /// Check family: `artifact-completeness`, `task-consistency`,
    /// `scenario-consistency`, `review-state-drift`,
    /// `scenario-open-questions`, `link-adjacent-drift`,
    /// `criterion-path-existence`, `body-path-existence`,
    /// `line-number-citations`, `criterion-labels`, `disposition-drift`,
    /// `cross-spec-impact-drift`, `spec-integrity`, or `plan-consistency`,
    /// matching the
    /// `family:` literals the primitive emits.
    pub family: String,
    /// Severity tier: `blocking` or `advisory`. Which family takes which is
    /// `schema::descriptions::CHECK_ARTIFACTS`.
    pub severity: AnalyzeSeverity,
    /// Human-readable description of the finding.
    pub message: String,
    /// Repo-relative path of the artifact the finding anchors to.
    pub path: String,
}

/// One target a family could not examine.
///
/// Distinguishes *"examined the subject and found nothing"* from *"could not
/// examine the subject"* (`QUAL-CLAIM-001`). The families added by spec 045
/// read targets that may be unreadable — a link's destination, a criterion's
/// path — and 045 forbids escalating an unreadable one into a finding. Without
/// this list, a family that examined every target and found nothing would
/// return exactly what a family that could examine nothing returns, and a
/// caller would read the reassuring one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SkippedTarget {
    /// Family that skipped it, matching [`ArtifactFinding::family`], or
    /// `outward-link` for a file in the feature directory that links outside
    /// the project, which no family reads.
    pub family: String,
    /// Why it could not be examined — a closed set, so repeat runs over
    /// unchanged inputs are byte-identical: `target-missing`,
    /// `target-unparseable`, `no-readable-state`, `outside-project` (a path
    /// family's candidate whose resolution leaves the project, lexically or
    /// through a symbolic link),
    /// `root-absent`, `ships-to-adopter`, `artifact-unreadable`, `not-a-live-claim`,
    /// `never-existed`, `status-gated` (a path family that does not examine a
    /// spec at its status, the target its `spec.md`), or `gitignored` (a
    /// criterion path the repository's own ignore rules ignore).
    pub reason: String,
    /// Repo-relative path of the target that was not examined.
    pub path: String,
}

/// Result for `check-artifacts`: inline up to `[artifacts] read-size-bytes`,
/// and past it with `findings` and `skipped` in the file `lists-file` names
/// (spec 080, AC7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckArtifactsResult {
    /// Feature directory name echoed from the args.
    pub feature: String,
    /// Spec frontmatter `status` the tier classification ran against, or
    /// `unreadable` when `spec.md` is a link that leaves the project, which
    /// ends the run with only the `outward-link` skip.
    pub status: String,
    /// Findings across the families the compiled description lists, each
    /// carrying its family name. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<Vec<ArtifactFinding>>,
    /// Entries in `findings`, in either form.
    pub findings_count: usize,
    /// `true` when no family produced a finding.
    ///
    /// Deliberately **not** widened to account for [`Self::skipped`]:
    /// redefining it would silently change the verdict the families
    /// predating spec 045 produce. The assurance lives in the pair —
    /// `clean` with a zero `skipped-count` is verified-clean, `clean` with a
    /// non-zero one is partially examined.
    pub clean: bool,
    /// Targets no family could examine. Every family records here a target
    /// it could not examine, with a reason from the closed set
    /// [`SkippedTarget`] names; a link in the feature directory that leaves
    /// the project is recorded under the family `outward-link`. Absent in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<SkippedTarget>>,
    /// Entries in `skipped`, in either form.
    pub skipped_count: usize,
    /// Repo-relative path to the spec file.
    pub path: String,
    /// Where `findings` and `skipped` are: in this result, or past the read
    /// size in the file `lists-file` names.
    pub form: ListsForm,
    /// In the file form, the file holding both lists whole, from the project
    /// root: a JSON object with their two keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-artifact-size -------------------------------------------------------

/// Args for `check-artifact-size`. Measures one feature's spec artifacts, the
/// four project files, or both, against the configured read size and reports
/// each an agent may not read in one call. A call names `feature`,
/// `project-files`, or both; naming neither is an argument error. Read-only.
/// See `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckArtifactSizeArgs {
    /// Feature directory name under the configured spec root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub feature: Option<String>,
    /// Measure the four project files: `AGENTS.md` at the project root and
    /// `system.md`, `events.md` and `errors.md` under the spec root.
    #[serde(default)]
    #[arg(long)]
    pub project_files: bool,
    /// Measure each project file's and each part's index copy against its
    /// `HEAD` copy, for the pre-commit hook. Requires `project-files`;
    /// excludes `feature`.
    #[serde(default)]
    #[arg(long)]
    pub staged: bool,
}

/// Where the threshold a check ran at came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ThresholdSource {
    /// `[artifacts] read-size-bytes` is unset, or there is no config file.
    Default,
    /// A positive integer was read from the config file and used. Any other
    /// value halts the check rather than being reported here (`CFG-ENV-008`).
    Config,
}

/// The threshold a check ran at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReadSizeThreshold {
    /// Bytes: the configured value, or the 50,000-byte default.
    pub bytes: u64,
    /// Where `bytes` came from.
    pub source: ThresholdSource,
}

/// The kind of spec artifact a subject is, which decides its fixes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ArtifactKind {
    /// `spec.md`.
    Spec,
    /// `plan.md`.
    Plan,
    /// `tasks.md`.
    Tasks,
    /// `data-model.md`.
    DataModel,
    /// A `*.md` directly under `scenarios/`.
    Scenario,
    /// One of the four project files: `AGENTS.md`, or `system.md`,
    /// `events.md` or `errors.md` under the spec root.
    ProjectFile,
    /// A part of a project file: a `*.md` directly under its parts directory,
    /// `.ductus/docs/{agents,system,events,errors}/` (spec 087).
    ProjectPart,
}

/// A fix for an oversized artifact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum FixKind {
    /// Prune the spent sections of `tasks.md`.
    Prune,
    /// Split the spec, by hand: no command splits one.
    Split,
    /// Trim the file.
    Trim,
    /// Promote the scenario to its own spec.
    Promote,
    /// Move a project file's entries to their homes, with the prune
    /// command's `--project` walk.
    PruneProject,
    /// Split a part into sibling parts, each named by its project file:
    /// parts do not nest (spec 087).
    SplitPart,
}

/// One fix an oversized artifact's warning names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ArtifactFix {
    /// Which fix.
    pub fix: FixKind,
    /// The fix as the warning words it.
    pub text: String,
}

/// One subject artifact over the threshold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct OversizedArtifact {
    /// Repo-relative path of the artifact.
    pub path: String,
    /// What kind of artifact it is.
    pub kind: ArtifactKind,
    /// Its length on disk, in bytes.
    pub bytes: u64,
    /// Its read-page count: `bytes` over the threshold, rounded up. At least
    /// 2 for every oversized artifact.
    pub pages: u64,
    /// The fixes for its kind, in the spec's order. Never a waiver: only
    /// `/{project}:analyze` can record one, and it offers it itself.
    pub fixes: Vec<ArtifactFix>,
    /// The one-line warning the commands print as given.
    pub warning: String,
    /// The `artifact-size` finding message `/{project}:analyze` records.
    pub message: String,
    /// A stored waiver still covers this artifact: one recorded for the same
    /// path at a read-page count at least this one's.
    pub decided: bool,
    /// The stored waiver's key. Present exactly when `decided` is `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision_key: Option<String>,
}

/// Whether `analysis.md`'s stored decisions were read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionsState {
    /// There is no `analysis.md`.
    Absent,
    /// The list was read; it is empty when the record stores no decisions.
    Read,
    /// The list could not be read or did not parse. Nothing is decided, and
    /// a notice says so; the check does not fail.
    Unreadable,
}

/// Result for `check-artifact-size`: the shared keys at the top level, then
/// two flattened halves that share no key, so a result carries the keys of
/// whichever half the call asked for and nothing of the other.
///
/// Inline while it fits `[artifacts] read-size-bytes`, and past it with
/// `oversized`, `skipped` and `notices`, and the project half's `parts`,
/// `part-findings` and, when `staged`, `refused`, in the file `lists-file`
/// names, each count inline in both forms (specs 063 and 087, BE-PAYLOAD-001).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckArtifactSizeResult {
    /// The threshold the check ran at.
    pub threshold: ReadSizeThreshold,
    /// Subjects that exist and were measured.
    pub examined: u32,
    /// Where `oversized`, `skipped` and `notices` are: in this result, or
    /// past the read size in the file `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// Subjects over the threshold, in subject order: the spec's, then the
    /// project files', then their parts'. Empty means none over it among the
    /// `examined`; it says nothing about the `skipped`. Absent in the file
    /// form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oversized: Option<Vec<OversizedArtifact>>,
    /// Entries in `oversized`, in either form.
    #[serde(default)]
    pub oversized_count: usize,
    /// Subjects that exist but could not be measured: family
    /// `artifact-size`, reason `artifact-unreadable`. A spec subject that does
    /// not exist is never listed; an absent project file is reported in
    /// `project-files` instead. With `project-files`, an unreadable part is
    /// listed, and so is a directory under `.ductus/docs/` that could not be
    /// listed, so the parts it holds are unknown rather than none. The spec's
    /// `scenarios/` directory is also listed when it cannot be listed or an
    /// entry in it fails to read, and, with `staged` and `project-files`, `.ductus/docs`
    /// when the index cannot be read. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<SkippedTarget>>,
    /// Entries in `skipped`, in either form.
    #[serde(default)]
    pub skipped_count: usize,
    /// Notices every caller shows: a line per unknown `[artifacts]` key, then
    /// that the stored decisions could not be read. An invalid threshold is an
    /// error, never a notice. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notices: Option<Vec<String>>,
    /// Entries in `notices`, in either form.
    #[serde(default)]
    pub notices_count: usize,
    /// In the file form, the file holding `oversized`, `skipped` and
    /// `notices` whole, from the project root, and with `project-files` also
    /// `parts` and, unless `staged`, `part-findings`, and, when `staged`,
    /// `refused`: a JSON object with those keys, each present even when empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
    /// The feature half; absent when no `feature` was named.
    #[serde(flatten)]
    pub spec: Option<SizeSpecHalf>,
    /// The project-file half; absent unless `project-files` was set.
    #[serde(flatten)]
    pub project: Option<SizeProjectHalf>,
}

/// The keys of a `check-artifact-size` result that describe a feature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SizeSpecHalf {
    /// Feature directory name echoed from the args.
    pub feature: String,
    /// The spec's frontmatter `status`. At `done`, each spec subject's warning
    /// states once that a fix reopens the spec only if it leaves an unchecked
    /// box in its `tasks.md` or an unticked criterion in its `spec.md`.
    pub status: String,
    /// Whether the stored decisions behind `decided` were read.
    pub decisions: DecisionsState,
    /// Repo-relative path to the spec file.
    pub path: String,
}

/// The keys of a `check-artifact-size` result that describe the project
/// files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SizeProjectHalf {
    /// One record per project file, in subject order: `AGENTS.md`, then
    /// `system.md`, `events.md` and `errors.md` under the spec root.
    pub project_files: Vec<ProjectFileSize>,
    /// One record per part of a project file (spec 087), by project file in
    /// subject order, then by name as scenarios are ordered: on disk, every
    /// `*.md` directly under `.ductus/docs/{agents,system,events,errors}/`,
    /// linked or not; staged, every index entry there. Empty when there are
    /// none. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<PartSize>>,
    /// Entries in `parts`, in either form.
    #[serde(default)]
    pub parts_count: usize,
    /// The integrity findings over the parts and what sits beside them under
    /// `.ductus/docs/`, sorted by path: a link to a missing part, a part its
    /// project file does not link, a markdown file in a subdirectory of a
    /// parts directory, a directory there other than the parts directories, and a
    /// markdown file directly under `.ductus/docs/`. None holds `done` or
    /// stops a commit. Absent in the file form, and under `staged`, where
    /// they are not computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_findings: Option<Vec<PartFinding>>,
    /// Entries in `part-findings`, in either form; absent under `staged`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_findings_count: Option<usize>,
    /// Staged only: the path of each refused project file, then of each
    /// refused part, in subject order. Empty when none is refused. Absent in
    /// the file form, and without `staged`, where nothing is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<Vec<String>>,
    /// Staged only: entries in `refused`, in either form, which the CLI's
    /// exit reads; absent without `staged`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused_count: Option<usize>,
}

/// One part's measurement (spec 087).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PartSize {
    /// Project-relative path.
    pub path: String,
    /// The project-relative path of the project file it is a part of.
    pub project_file: String,
    /// `measured`, or `unreadable` (also in `skipped`): a part is never
    /// `absent`, since only what exists is listed.
    pub state: ProjectSizeState,
    /// Its length: on disk, or in the index when `staged`. Present exactly
    /// when `state` is `measured`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// Whether its project file links it. Absent under `staged`, where
    /// linkage is not computed, and when its project file exists but could
    /// not be read, so its links are unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linked: Option<bool>,
    /// Staged mode only: the length of its `HEAD` copy; absent when `HEAD`
    /// has none, or the repository has no commits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_bytes: Option<u64>,
    /// Staged mode only, for a measured part: whether the commit is refused,
    /// because the staged copy is over the threshold and either has no `HEAD`
    /// copy or is larger than it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<bool>,
}

/// Whether a project file was measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectSizeState {
    /// It exists and was measured.
    Measured,
    /// It does not exist (or, staged, is not in the index): a state, never
    /// "clean".
    Absent,
    /// It exists but could not be measured; it is also in `skipped`.
    Unreadable,
}

/// One project file's measurement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ProjectFileSize {
    /// Project-relative path.
    pub path: String,
    /// Which project file it is.
    pub kind: ProjectFileKind,
    /// Whether it was measured.
    pub state: ProjectSizeState,
    /// Its length: on disk, or in the index when `staged`. Present exactly
    /// when `state` is `measured`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// Staged mode only: the length of its `HEAD` copy; absent when `HEAD`
    /// has none, or the repository has no commits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_bytes: Option<u64>,
    /// Staged mode only, for a measured file: whether the commit is refused,
    /// because the staged copy is over the threshold and either has no `HEAD`
    /// copy or is larger than it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<bool>,
}

/// What is wrong with a project file's parts, or with what sits beside them
/// under `.ductus/docs/` (spec 087, *Integrity*). Each is reported, never
/// clean, and none holds a spec's `done` or stops a commit.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum PartFindingKind {
    /// A project file's link resolves into a parts directory, to no file.
    MissingPart,
    /// A part its own project file does not link.
    UnlinkedPart,
    /// A markdown file in a subdirectory of a parts directory: parts do not
    /// nest.
    NestedFile,
    /// A directory under `.ductus/docs/` other than the parts directories, and
    /// other than `constitution/` in a repository whose root holds a
    /// `constitution.md`, a shared constitution's own.
    NotAPartsDirectory,
    /// A markdown file directly under `.ductus/docs/`, which holds parts
    /// directories alone.
    NotAPart,
}

/// One integrity finding over the project files' parts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct PartFinding {
    /// What is wrong.
    pub kind: PartFindingKind,
    /// The project-relative path it is about: the missing part, the unlinked
    /// part, the nested file, the stray directory or the stray file.
    pub path: String,
    /// The finding, worded by the runtime, with its fix.
    pub message: String,
}

// -- derive-routing-candidates -------------------------------------------------

/// Args for `derive-routing-candidates`. Derives the homes new work could
/// belong to, so `/ductus:specify` can run the routing decision *before*
/// `create-feature` writes anything (spec 022 scenario
/// `specify-routes-before-scaffolding`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct DeriveRoutingCandidatesArgs {
    /// The proposed work, in the requester's words — `/ductus:specify`'s
    /// feature description. Matching is lexical over this text.
    ///
    /// The `title` alias reads the key `create-feature` already consumes, so
    /// the exec walker binds both primitives from one context value instead of
    /// the operator supplying the same string under two names.
    #[serde(alias = "title")]
    #[arg(long)]
    pub description: String,
    /// The command whose routing tree already ran, when one did (e.g.
    /// `groom`). Present means the decision has been made already, so
    /// `gate-required` comes back false and the caller does not ask twice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[arg(long)]
    pub routed_by: Option<String>,
}

/// One derived home the proposed work could belong to instead of a new spec.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RoutingCandidate {
    /// Route from the `routeInboxItem` vocabulary this candidate implies:
    /// `rule` (amend an existing rule surface) or `scenario` (add a scenario
    /// to an existing spec). `spec` — create a new one — is the absence of
    /// candidates, never a candidate itself.
    pub route: String,
    /// Which derivation produced it: `path-claim`, `runtime-work`,
    /// `rule-surface`, or `spec-corpus`. Ordered by that precedence in the
    /// result.
    pub source: String,
    /// The home: a rule-file basename, or a feature slug.
    pub target: String,
    /// Repo-relative path of the target.
    pub path: String,
    /// Target spec's frontmatter `status`; empty for a rule-file candidate
    /// and for a spec whose frontmatter could not be read.
    #[serde(default)]
    pub status: String,
    /// `true` when accepting this candidate implies the `done → in-progress`
    /// back-edge, so the confirmation can name the reopen before it happens
    /// exactly as `/ductus:groom`'s does.
    pub reopens: bool,
    /// Why it matched — the path its plan changed, the shared tokens, or the
    /// runtime artifact named. Surfaced in the gate so the operator can judge
    /// the match rather than take it on trust.
    pub reason: String,
}

/// One derivation source that could not be examined. The reason a
/// zero-candidate result is not automatically *no candidate found*.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RoutingSkip {
    /// Source that could not run: `path-claim`, `runtime-work`,
    /// `rule-surface`, or `spec-corpus`.
    pub source: String,
    /// What stopped it, in the operator's terms.
    pub reason: String,
    /// Repo-relative path the source would have read; empty when the source
    /// has no single path.
    #[serde(default)]
    pub path: String,
}

/// Result for `derive-routing-candidates`.
///
/// `candidates` empty with `skipped` empty is **no candidate found** — every
/// source ran and matched nothing, so a new spec is the right answer.
/// `candidates` empty with `skipped` non-empty is **could not derive
/// candidates** — a different answer that must not be reported as the first
/// (`QUAL-CLAIM-001`). `sources-examined` is what makes the distinction
/// checkable rather than inferred.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct DeriveRoutingCandidatesResult {
    /// The description the derivation ran against, echoed so the routing
    /// extension point downstream reads one key whichever name the caller
    /// supplied it under.
    pub description: String,
    /// Derived homes, ordered by source precedence (`path-claim`,
    /// `runtime-work`, `rule-surface`, `spec-corpus`); `path-claim`'s by the
    /// claim's rank (an exact path, then a glob, then a directory), then by
    /// spec number, and each other source's in its listing's order, rule files
    /// by name and specs by number, for a stable render. Absent in the file
    /// form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidates: Option<Vec<RoutingCandidate>>,
    /// Entries in `candidates`, in either form.
    pub candidates_count: usize,
    /// The paths the description names, read from its inline code spans by
    /// the acceptance-criterion path grammar after any line-number citation is
    /// stripped. Absent when it names none, which is not the same answer as a
    /// named path every plan's claims miss (`unclaimed-paths`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub named_paths: Vec<String>,
    /// Each named path no plan's Affected Files claims, exactly, by glob or by
    /// directory: code no spec's plan changed. Listed only once every plan was
    /// read, since an unread plan may claim it; absent when none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unclaimed_paths: Vec<String>,
    /// Sources that ran to completion. A source appears here or in
    /// `skipped`, never both and never neither.
    pub sources_examined: Vec<String>,
    /// Sources that could not be examined.
    #[serde(default)]
    pub skipped: Vec<RoutingSkip>,
    /// `false` when `routed-by` named a command whose tree already ran — the
    /// caller skips the routing decision and its confirmation rather than
    /// asking a question that has been answered.
    pub gate_required: bool,
    /// `true` when at least one source could not be examined, so the caller
    /// reports *could not derive candidates* rather than *none found*.
    pub derivation_incomplete: bool,
    /// Where `candidates` is: in this result, or, past the read size, in the
    /// file `lists-file` names (spec 080, AC7).
    pub form: ListsForm,
    /// In the file form, the file holding `candidates` whole, from the
    /// project root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-orphaned-references -------------------------------------------------

/// Args for `check-orphaned-references`. Reports adopter-owned files whose
/// references to ductus-managed paths no longer resolve — the runtime half of
/// spec 027's `migration-chain-reference-integrity`, invoked from both
/// `/ductus:analyze` §Project-level consistency and the bootstrap's
/// migration-batch end (spec 067 scenario `orphaned-reference-check`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckOrphanedReferencesArgs {}

/// One adopter-owned reference that does not resolve.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct OrphanedReference {
    /// Repo-relative path of the adopter-owned file carrying the reference.
    pub referrer: String,
    /// The ductus-managed path it names, which does not exist.
    pub target: String,
    /// 1-based line number within `referrer`.
    pub line: u32,
    /// Registry entry whose `target_paths` covers `target`, when the registry
    /// was readable. Empty under `watermark` attribution — an empty string is
    /// *not* a migration named "", and the `attribution` field is what tells
    /// a caller which reading applies.
    #[serde(default)]
    pub migration: String,
}

/// A referrer the check could not read, recorded so a zero `findings-count` is
/// never mistaken for a verified-clean tree.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct OrphanedReferenceSkip {
    /// Repo-relative path that went unexamined.
    pub path: String,
    /// Why, in the operator's terms.
    pub reason: String,
}

/// Result for `check-orphaned-references`.
///
/// `findings` empty with `skipped` empty is **examined and clean**. `findings`
/// empty with `skipped` non-empty is **could not examine**, and the caller must
/// not render it as assurance (`QUAL-CLAIM-001`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckOrphanedReferencesResult {
    /// Unresolved references, in referrer then line order. Absent in the file
    /// form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<Vec<OrphanedReference>>,
    /// Entries in `findings`, in either form.
    pub findings_count: usize,
    /// Referrers examined, repo-relative — the subject the counts describe.
    /// A caller that reports "clean" quantifies it from this rather than
    /// asserting a property of files nobody enumerated. Absent in the file
    /// form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub examined: Option<Vec<String>>,
    /// Entries in `examined`, in either form.
    pub examined_count: usize,
    /// Referrers that could not be read, and referrers or referenced paths
    /// that are or run through a symbolic link leaving the project (never
    /// read or probed). Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<OrphanedReferenceSkip>>,
    /// Entries in `skipped`, in either form.
    pub skipped_count: usize,
    /// The path prefixes a reference had to carry to be examined at all —
    /// current *and* historical framework-managed roots.
    ///
    /// [`Self::examined`] bounds the claim by **subject** (which referrers were
    /// read); this bounds it by **scope** (which reference forms were
    /// recognized). Without it a clean result reads as "no orphans" when it
    /// means "no orphans among paths carrying one of these prefixes", and a
    /// reference outside the list cannot even be reported as skipped, because
    /// nothing recognized it as a reference. A caller quantifying a clean
    /// verdict states this alongside `examined` (spec 048 AC10 review).
    #[serde(default)]
    pub matched_prefixes: Vec<String>,
    /// `registry` when `framework/migrations.toml` was readable and findings
    /// carry a `migration`; `watermark` when it was not, and `last-applied`
    /// is the only migration context available.
    pub attribution: String,
    /// Where `findings`, `examined` and `skipped` are: in this result, or past
    /// the read size in the file `lists-file` names (`BE-PAYLOAD-001`; spec
    /// 067).
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the three lists whole, from the
    /// project root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
    /// `[migrations].last_applied` from the active config file — the adopter's
    /// migration watermark. Empty when no `[migrations]` section exists, which
    /// means *no migration has been applied*, not *a migration named ""*.
    #[serde(default)]
    pub last_applied: String,
}

// -- check-corpus-links --------------------------------------------------------

/// Which markdown files `check-corpus-links` examines.
///
/// One resolver, two subjects. The link grammar, the code-span stripping,
/// the shape filter, and the lexical resolution are identical either way —
/// what differs is the enumeration, and it differs for a stated reason
/// rather than by accident (spec 026 scenario `link-check-consolidation`).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::ValueEnum,
)]
#[serde(rename_all = "kebab-case")]
pub enum LinkScope {
    /// Every `.md` file under the configured spec root. The default, and
    /// the adopter-facing subject: it is what the shipped pre-commit hook
    /// checks, and it needs no git index.
    #[default]
    SpecCorpus,
    /// Every tracked `.md` file in the repository. The maintainer subject —
    /// `/{project}:audit` Family 26 — which reaches framework sources,
    /// scripts, and the audit's own documentation, none of which an adopter
    /// has any business being told about.
    ///
    /// Enumerated from the **git index** rather than a worktree walk, so an
    /// untracked draft is never reported and `runtime/target` is never
    /// descended into.
    Repository,
}

/// Args for `check-corpus-links`. Reports relative markdown links that
/// resolve to nothing, over the subject `scope` names.
///
/// Three checks sit near this ground and none of them covers it:
/// `check-orphaned-references` scopes to the adopter-owned bootstrap referrers
/// pointing into ductus-managed roots, `/{project}:analyze` is bounded to one
/// feature plus its declared dependencies, and `/{project}:audit` Family 26
/// performs exactly the right check but is maintainer-only — adopters never
/// invoke it. So an adopter who deletes or renames a spec directory dangles
/// every inbound pointer and nothing reports it (spec 067 scenario
/// `adopter-corpus-link-integrity`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckCorpusLinksArgs {
    /// The subject to examine. Defaults to the spec corpus, so an adopter's
    /// hook and every existing caller are unaffected by the widening.
    #[serde(default)]
    #[arg(long, value_enum, default_value_t)]
    pub scope: LinkScope,
}

/// One relative link whose target does not exist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct BrokenCorpusLink {
    /// Repo-relative path of the file carrying the link.
    pub path: String,
    /// 1-based line number, counting from the top of the file (frontmatter
    /// included), so the citation matches what an editor shows.
    pub line: usize,
    /// The link target exactly as written, fragment included.
    pub target: String,
    /// What to do about it. A target that resolves one directory up is the
    /// dominant class — a scenario lives one tier deeper than its spec, so
    /// one `../` too few renders fine and resolves to nothing — and naming
    /// that case turns a report into a fix.
    pub guidance: String,
}

/// A file the scan could not read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CorpusLinkSkip {
    /// Repo-relative path of the file.
    pub path: String,
    /// Why it could not be examined.
    pub reason: String,
}

/// Result for `check-corpus-links`.
///
/// `broken` empty with `skipped` empty **and** a non-zero `examined` is
/// examined-and-clean. `broken` empty with anything in `skipped`, or with
/// `examined` at zero, is **could not examine** — a caller must not render
/// either as assurance (`QUAL-CLAIM-001`). That distinction is the whole
/// reason the counts are returned rather than a bare list.
///
/// Inline up to `[artifacts] read-size-bytes`, and past it with `broken`,
/// `examined` and `skipped` in the file `lists-file` names, their counts
/// inline (spec 080, AC7).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckCorpusLinksResult {
    /// Broken links, in file then line order. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub broken: Option<Vec<BrokenCorpusLink>>,
    /// Entries in `broken`, in either form.
    pub broken_count: usize,
    /// Markdown files actually read, repo-relative — the subject the verdict
    /// describes. A zero `examined-count` with a zero `broken-count` is not a clean corpus.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub examined: Option<Vec<String>>,
    /// Entries in `examined`, in either form.
    pub examined_count: usize,
    /// Files that could not be read, or that are or lie under a symbolic link
    /// out of the base (`outward-link`, never read). Never silent: such a file
    /// is one whose links were never checked. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<CorpusLinkSkip>>,
    /// Entries in `skipped`, in either form.
    pub skipped_count: usize,
    /// Files excluded **by construction**, because a link that does not
    /// resolve here is their correct state. On both scopes: the
    /// adopter-facing templates under `{specs-root}/templates/`, whose links
    /// resolve in a scaffolded feature directory rather than in the
    /// template's own. On the repository scope also: every registry agent's
    /// generated command copies, `framework/templates/project/`,
    /// `runtime/tests/`, and — in a framework checkout only, where
    /// `framework/reference/` holds their sources — the generated
    /// `.ductus/reference/` copies (067 scenario
    /// `generated-reference-copies-are-excluded`).
    ///
    /// Counted rather than dropped, so the scope of the verdict is legible.
    ///
    /// On the spec-corpus scope, generated command copies are **not** counted
    /// here and are not an exclusion: they sit outside the spec root
    /// entirely, so they were never part of that subject. The distinction
    /// matters for reading the number — this counts what was in scope and
    /// deliberately not examined, never everything unexamined.
    pub excluded_by_construction: u32,
    /// Link targets skipped as documentation **shapes** rather than
    /// references — a target carrying `NNN`, a `{placeholder}`, a `*`, or a
    /// bare `...`. Prose names link syntax as often as it names files, and
    /// testing a shape against the filesystem manufactures findings out of
    /// documentation.
    pub shapes_skipped: u32,
    /// The spec root the scan walked, repo-relative — the configured
    /// `[paths] specs-root`, not an assumed `specs`. Reported on both
    /// scopes, since a repository scan still resolves it.
    pub specs_root: String,
    /// The subject actually examined, echoed so a reader of the result is
    /// never left inferring it from the counts. A repository scan and a
    /// spec-corpus scan of the same tree differ by hundreds of files, and
    /// a bare `examined` list does not say which one ran.
    pub scope: LinkScope,
    /// Set when the scan could not establish a subject at all: the spec root
    /// is absent or unreadable, so a zero `examined-count` means *nothing was looked
    /// at* rather than *nothing is broken*. Empty otherwise.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub guidance: String,
    /// Where `broken`, `examined` and `skipped` are: in this result, or past
    /// the read size in the file `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the three lists whole, from the
    /// project root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-step-references -----------------------------------------------------

/// Args for `check-step-references`. Reports `step N` prose references in a
/// command file that name a step the file does not have. Maintainer scope: the
/// subject is `framework/commands/` plus the bootstrap procedure, where
/// the drift originates, not the generated copies an adopter cannot repair,
/// and the `##` sections of each `framework/reference/` file that a numbered
/// step of its command reaches.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckStepReferencesArgs {}

/// One step-reference defect.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct StepReferenceFinding {
    /// Repo-relative path of the file the finding is in.
    pub file: String,
    /// 1-based line the reference sits on; `0` for a whole-file finding
    /// (`discontinuous`), which names no single line.
    pub line: usize,
    /// `unresolved`, `self-reference`, `discontinuous`, `unreached-section`,
    /// `empty-exemption`, `stale-exemption` or `misplaced-exemption` — a
    /// closed set, because the repairs differ.
    pub kind: String,
    /// The step number referenced; `0` for a whole-file finding and for the
    /// four section kinds, which name a reference file and its line.
    pub reference: u32,
    /// What is wrong, in the maintainer's terms.
    pub message: String,
}

/// A reference section kept without a step naming it, with the reason its
/// heading's `<!-- audit:kept <reason> -->` marker states.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ExemptSection {
    /// The `##` heading's text.
    pub section: String,
    /// The marker's stated reason.
    pub reason: String,
}

/// One reference file's reachability: how many `##` sections it holds and
/// which of them are exempt. `sections: 0` is the no-sections state, which is
/// not a pass.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReferenceReach {
    /// Repo-relative path of the reference file.
    pub reference: String,
    /// Its `##` sections outside fenced blocks and comments.
    pub sections: u32,
    /// The sections a valid marker exempts.
    pub exempt: Vec<ExemptSection>,
}

/// A file the check could not read, recorded so a zero `findings-count` is never
/// mistaken for a verified-clean corpus.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct StepReferenceSkip {
    /// Repo-relative path that could not be examined.
    pub path: String,
    /// Why it could not be.
    pub reason: String,
}

/// Result of `check-step-references`. Its six lists are inline while the
/// result fits `[artifacts] read-size-bytes`, and past it in the file
/// `lists-file` names, each list's count inline in both forms.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckStepReferencesResult {
    /// Every defect found, in file then line order. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<Vec<StepReferenceFinding>>,
    /// Entries in `findings`, in either form.
    pub findings_count: usize,
    /// Files read. A file with no `## Instructions` section is examined and
    /// contributes nothing, which is correct rather than a gap. Absent in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub examined: Option<Vec<String>>,
    /// Entries in `examined`, in either form.
    pub examined_count: usize,
    /// The subset carrying numbered Instructions steps — the files this
    /// check can actually say something about. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with_steps: Option<Vec<String>>,
    /// Entries in `with-steps`, in either form.
    pub with_steps_count: usize,
    /// Files whose Instructions section is not one procedure: its numbered
    /// steps are not a single ascending run from 1 of at least three, so a
    /// file with no numbered step, too few, or several lists (`amend.md`
    /// restarts at 1 under each subsection, `status.md` uses three separate
    /// one-item lists) is named here. Their references cannot be resolved
    /// against a single set without inventing findings, so they are named
    /// here rather than examined. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_a_procedure: Option<Vec<String>>,
    /// Entries in `not-a-procedure`, in either form.
    pub not_a_procedure_count: usize,
    /// Files that could not be read. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<StepReferenceSkip>>,
    /// Entries in `skipped`, in either form.
    pub skipped_count: usize,
    /// One entry per reference file judged, in path order. Absent in the
    /// file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reachability: Option<Vec<ReferenceReach>>,
    /// Entries in `reachability`, in either form.
    pub reachability_count: usize,
    /// `##` sections judged, over every reference in `reachability`.
    #[serde(default)]
    pub sections_examined: u32,
    /// Sections a valid marker exempts.
    #[serde(default)]
    pub sections_exempt: u32,
    /// Sections no step reaches and no valid marker exempts: the
    /// `unreached-section` findings.
    #[serde(default)]
    pub sections_unreached: u32,
    /// References holding no `##` section, which have nothing to reach.
    #[serde(default)]
    pub references_without_sections: u32,
    /// `step N` mentions outside the Instructions section, counted but never
    /// resolved: a numbered list elsewhere in the file restarts at 1 and is a
    /// different list. (A command's reference, whose
    /// sub-procedures restart the same way, is its own file under
    /// `framework/reference/` and outside this step subject.) Present so a zero `findings-count` is not read as *every
    /// reference in the file resolves* (`QUAL-CLAIM-001`).
    #[serde(default)]
    pub references_out_of_subject: u32,
    /// Set when the check could not establish a subject at all.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub guidance: String,
    /// Where the six lists are: in this result, or past the read size in the
    /// file `lists-file` names.
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the six lists whole, from the
    /// project root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-command-flags -------------------------------------------------------

/// Args for `check-command-flags`. Reports flags a command's Flags table
/// documents but its `argument-hint:` frontmatter omits — the surface a host
/// renders, so an omitted flag is one the operator is never shown. Maintainer
/// scope: the subject is `framework/commands/`, where the divergence
/// originates, not the generated copies an adopter cannot repair.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckCommandFlagsArgs {}

/// One documented-but-unsurfaced flag.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CommandFlagFinding {
    /// Repo-relative path of the command source.
    pub command: String,
    /// Which direction of the contract this finding is about. `flag-unsurfaced`
    /// is direction 1 — a `Flags` table flag the hint omits, or a `Flags`
    /// table with no hint at all; `hint-unreachable` is direction 3 — a
    /// declared hint with no substitution token in the body, so the host
    /// discards the argument. The two render different fixes, so a consumer
    /// must be able to tell them apart without reading `reason` prose.
    #[serde(default)]
    pub direction: String,
    /// The flag the table documents, e.g. `--since`. Empty for the
    /// whole-file case — a Flags table with no `argument-hint` at all — which
    /// names no single flag because every one of them is unsurfaced.
    #[serde(default)]
    pub flag: String,
    /// What is wrong, in the maintainer's terms.
    pub reason: String,
}

/// A command file the check could not read, recorded so a zero `findings-count`
/// is never mistaken for a verified-clean surface.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CommandFlagSkip {
    /// Repo-relative path that went unexamined.
    pub path: String,
    /// Why, in the maintainer's terms.
    pub reason: String,
}

/// Result for `check-command-flags`.
///
/// `findings` empty with `skipped` empty is **examined and clean** — but only
/// over the subject `with-flags-table` names. A command documenting flags in
/// prose rather than a table is examined and contributes nothing, so the two
/// counts are what let a caller state which claim it is making
/// (`QUAL-CLAIM-001`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckCommandFlagsResult {
    /// Unsurfaced flags, in command then table order. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<Vec<CommandFlagFinding>>,
    /// Entries in `findings`, in either form.
    pub findings_count: usize,
    /// Command sources read, repo-relative and sorted. Absent in the file
    /// form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub examined: Option<Vec<String>>,
    /// Entries in `examined`, in either form.
    pub examined_count: usize,
    /// The subset of `examined` that carries a Flags table — the actual
    /// subject. A clean result quantifies itself from this, not from
    /// `examined`, since a command with no table cannot produce a finding.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with_flags_table: Option<Vec<String>>,
    /// Entries in `with-flags-table`, in either form.
    pub with_flags_table_count: usize,
    /// The subset of `examined` that declares an `argument-hint:` — the
    /// subject of the token direction. A command with no hint has no
    /// interface to be unreachable, so it cannot produce that finding; a
    /// clean result quantifies the direction from this, not from `examined`.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with_argument_hint: Option<Vec<String>>,
    /// Entries in `with-argument-hint`, in either form.
    pub with_argument_hint_count: usize,
    /// Command sources that could not be read, and a command directory or
    /// source that is a link leaving the project (never listed or read).
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<CommandFlagSkip>>,
    /// Entries in `skipped`, in either form.
    pub skipped_count: usize,
    /// Directory the run enumerated, so a caller can tell a genuinely
    /// table-free corpus from a wrong working directory.
    pub commands_dir: String,
    /// Set when the run examined command files but found no Flags table at
    /// all. Two empty sets compare equal, so without this an extraction
    /// failure returns the payload of a clean run. Empty otherwise — the
    /// common case stays quiet, so its silence means "examined and current".
    #[serde(default)]
    pub guidance: String,
    /// Where the five lists are: in this result, or past the read size in the
    /// file `lists-file` names (`BE-PAYLOAD-001`; spec 067).
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the lists whole, from the project
    /// root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- check-unfolded-specs ------------------------------------------------------

/// Args for `check-unfolded-specs`. Takes none: the subject is the whole
/// spec corpus, which the primitive resolves through `[paths] specs-root`
/// exactly as every other corpus reader does.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct CheckUnfoldedSpecsArgs {}

/// One branch-scoped spec still present in the working tree.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct UnfoldedSpec {
    /// Directory basename (e.g., `1234.1-widget-cache`).
    pub feature: String,
    /// The branch identifier the directory is numbered under — the `1234`
    /// of `1234.1-widget-cache`. Reported separately so a caller can group
    /// a branch's specs without re-parsing the name.
    pub identifier: String,
    /// The upstream spec this one folds into, or `None` when the spec
    /// declares none.
    ///
    /// `None` is a real state rather than an error: `create-feature`
    /// refuses branch-scoped creation without a target, so a spec reaching
    /// here without one was hand-edited to stand on its own — the
    /// supported way to keep such a directory. A caller reports it, and
    /// does not infer a target for it.
    #[serde(default)]
    pub folds_into: Option<String>,
    /// The spec's frontmatter `status`, so a caller can say where in the
    /// pipeline the un-folded work sits.
    pub status: String,
}

/// Result for `check-unfolded-specs`.
///
/// A zero `unfolded-count` with a non-zero `examined` is **examined and clean**;
/// zero with `examined` zero means the corpus held no feature directories
/// at all, which is not the same claim (`QUAL-CLAIM-001`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct CheckUnfoldedSpecsResult {
    /// Surviving branch-scoped specs, in the corpus order
    /// `list_feature_dirs` establishes. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unfolded: Option<Vec<UnfoldedSpec>>,
    /// Entries in `unfolded`, in either form.
    pub unfolded_count: usize,
    /// Feature directories scanned — **every** form, not just the
    /// branch-scoped ones. The count bounds the claim by subject: it is what
    /// separates "no branch-scoped specs survive" from "nothing was looked
    /// at", which an empty list alone cannot express.
    pub examined: u32,
    /// Where `unfolded` is: in this result, or past `[artifacts]
    /// read-size-bytes` in the file `lists-file` names (spec 080, AC7).
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding `unfolded` whole, from the project
    /// root: a JSON object with its key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- rewrite-spec-links --------------------------------------------------------

/// Args for `rewrite-spec-links`. Re-points every inbound pointer to a
/// retiring or renamed feature directory at its fold target — body links
/// across the corpus, the `folds-into` frontmatter field, and the path
/// references `check-orphaned-references` would report in the files it reads
/// — the spec root's `system.md` and adopter-owned root files such as
/// `README.md` and `.githooks/pre-commit` — alike.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct RewriteSpecLinksArgs {
    /// The retiring or renamed feature directory name, e.g.
    /// `1234.1-widget-cache`, held to the same name rule as the feature half
    /// of `to` and refused as an invalid argument before anything is read; the
    /// directory need not exist. Matched as a whole path segment, so a
    /// directory whose name merely starts with this one is left alone.
    #[arg(long)]
    pub from: String,
    /// The fold target: a feature directory name, optionally with a
    /// scenario slug after a `/` — `050-alpha` or `050-alpha/eviction`.
    ///
    /// Without a scenario the rewrite keeps each link's tail, so
    /// `../<from>/plan.md` becomes `../050-alpha/plan.md` — right for a
    /// rename, while on a body-edit fold or a consolidation a tail other
    /// than `spec.md` or one under `scenarios/` names the target's own file,
    /// which received none of the moved content; the result lists each such
    /// reference in `kept-tails`. With a scenario, a link with a
    /// `scenarios/<name>` tail keeps its tail and fragment, since the fold
    /// carries each of the retiring directory's scenarios across under its
    /// own slug on either route (`../<from>/scenarios/inner.md` becomes
    /// `../050-alpha/scenarios/inner.md`); the directory's other files did
    /// not survive individually — their content landed in the routed
    /// scenario — so every other inbound link collapses onto
    /// `<feature>/scenarios/<slug>.md`. Neither is listed. On either target,
    /// a `scenarios/<name>` tail the retiring directory does not hold is
    /// listed in `kept-tails`, since no fold carried that scenario.
    #[arg(long)]
    pub to: String,
}

/// One file whose inbound pointers were re-pointed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RewrittenFile {
    /// Repo-relative path of the rewritten file.
    pub path: String,
    /// Pointers re-pointed within it — body links, path references in a
    /// referrer, plus any `folds-into` field. A file appears here only when
    /// this is non-zero.
    pub count: u32,
}

/// A referrer — one of the files `check-orphaned-references` reads, the spec
/// root's `system.md` among them — that `rewrite-spec-links` did not read, so
/// a reference in it to the retiring directory was neither re-pointed nor
/// ruled out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct ReferrerSkip {
    /// Repo-relative path of the referrer, as `check-orphaned-references`
    /// names it, or of a symbolic link under the spec root.
    pub path: String,
    /// Why it was not read: it is a symbolic link, which is not followed; a
    /// directory on its path is a link resolving outside the project; or it
    /// is not UTF-8 text, in the words `check-orphaned-references` uses when
    /// it skips the same file.
    pub reason: String,
}

/// A reference re-pointed under a feature-only target whose kept tail names
/// a file the fold did not write there.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct KeptTail {
    /// Repo-relative path of the file carrying the reference — a spec-root
    /// markdown file or a referrer.
    pub path: String,
    /// 1-based line number within `path`.
    pub line: u32,
    /// The reference as rewritten, e.g. `../050-alpha/plan.md`.
    pub reference: String,
}

/// A line that still names the retiring directory once the rewrite has run.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct SourceMention {
    /// Repo-relative path of a file the run examined.
    pub path: String,
    /// 1-based line number within `path`.
    pub line: u32,
}

/// Result for `rewrite-spec-links`.
///
/// A zero `rewritten-count` with a non-zero `examined` and a zero `skipped-count` is
/// **examined and nothing pointed here**. A non-zero `skipped-count` names
/// files that were not read, which the claim does not cover; and zero
/// with `examined` zero means no file was scanned at all, which is not the
/// same claim (`QUAL-CLAIM-001`). A non-zero `refused-count`, inline in both
/// forms, means the sweep did not complete: no zero `rewritten-count` or clean
/// re-run is claimed until a run's `refused-count` is zero.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RewriteSpecLinksResult {
    /// Files changed: those under the spec root in path order, then the
    /// referrers outside it in the order `check-orphaned-references` reads
    /// them. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rewritten: Option<Vec<RewrittenFile>>,
    /// Entries in `rewritten`, in either form.
    pub rewritten_count: usize,
    /// Files whose rewrite was **refused** because each changed after the sweep
    /// read it and before it wrote it (`BE-TXN-002`), project-relative, in the
    /// order of the sweep. Each is left exactly as the other writer made it,
    /// still naming the retiring directory, and is not in `rewritten`. A non-empty list means the sweep did
    /// **not** complete: run it again, which reads each file as it now is and
    /// re-points what still names the directory (`BE-TXN-004`); retire the
    /// directory only once a run's `refused-count` is zero. The `kept-tails` of the files the
    /// first run wrote are not repeated by the second. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<Vec<String>>,
    /// Entries in `refused`, in either form.
    pub refused_count: usize,
    /// Files scanned — each markdown file under the spec root outside the
    /// retiring directory, and each referrer outside the spec root, that was
    /// read. The subject the empty case describes. A referrer that was not
    /// read is listed in [`Self::skipped`] rather than counted, as a symbolic
    /// link under the spec root named `*.md` or to a directory is, and an
    /// absent referrer is neither.
    pub examined: u32,
    /// Referrers that were not read, `system.md` among them, in the order
    /// `check-orphaned-references` reads them, then each other symbolic link
    /// under the spec root named `*.md` or to a directory, in path order,
    /// which is not followed — a spec root that is itself a link is followed
    /// and not listed; every referrer is read, or listed here, before
    /// anything is written, and every other markdown file under the spec root
    /// is read then too, one that cannot be read as UTF-8 text stopping the
    /// run. A reference in a listed referrer is left as written; that check
    /// reports it once the directory is gone when it can read the file, and
    /// skips the file itself when it cannot. A reference in a listed
    /// spec-root link is left as written too, and `check-corpus-links`, which
    /// reads through the link, reports it once the directory is gone.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<ReferrerSkip>>,
    /// Entries in `skipped`, in either form.
    pub skipped_count: usize,
    /// References re-pointed under a feature-only target whose kept tail is
    /// neither empty, nor `spec.md`, nor under `scenarios/` —
    /// `../050-alpha/plan.md`, say. A body-edit fold writes the upstream
    /// `spec.md` and carries each scenario across under its own slug, so
    /// those tails land on a file the fold wrote; any other lands on the
    /// upstream spec's own file of that name, which the fold never wrote,
    /// and `check-orphaned-references`, which tests existence only, passes
    /// it. The reference is still re-pointed; it is listed so the caller can
    /// name it for the operator to judge. A scenario target keeps only a
    /// tail naming a carried scenario and replaces the rest. On either
    /// target, a `scenarios/{name}` tail the retiring directory does not hold
    /// — a scenario renamed before the fold, or never there — is listed too,
    /// since no fold carried it. In the order of `rewritten`, then by line.
    /// A run that fails part-way, on a write, returns none, and a re-run
    /// cannot list the kept tails of the files it had already re-pointed.
    /// Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept_tails: Option<Vec<KeptTail>>,
    /// Entries in `kept-tails`, in either form.
    pub kept_tails_count: usize,
    /// Lines of the files counted in [`Self::examined`] that still name the
    /// retiring directory once the rewrite has run — by its directory name,
    /// or by the number it is cited by (`050` for `050-alpha`, `1234.1` for
    /// `1234.1-widget`), as a whole token — in the order of `examined`, then
    /// by line. The rewrite moves links and path references, so what is left
    /// is prose, code spans, `cross-spec-impact:` entries, and the label of a
    /// re-pointed link that named the source: each a sentence about a spec
    /// that no longer exists, for the operator to keep as history or correct.
    /// `dependencies:` and `references:` entries are not listed, since the
    /// pre-commit hook regenerates them from the rewritten links. A token
    /// match, so a line can name something else that happens to share the
    /// number; and only the examined files are searched, so docs, code and
    /// any other file are not. Absent in the file form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mentions: Option<Vec<SourceMention>>,
    /// Entries in `mentions`, in either form.
    pub mentions_count: usize,
    /// Where the five lists are: in this result, or past `[artifacts]
    /// read-size-bytes` in the file `lists-file` names (spec 080, AC7).
    #[serde(default)]
    pub form: ListsForm,
    /// In the file form, the file holding the five lists whole, from the
    /// project root: a JSON object with their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lists_file: Option<String>,
}

// -- retire-feature ------------------------------------------------------------

/// Args for `retire-feature`. Removes a branch-scoped feature directory once
/// its content has been folded into the upstream spec that receives it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct RetireFeatureArgs {
    /// The branch-scoped feature directory to remove, e.g.
    /// `1234.1-widget-cache`.
    ///
    /// Must parse as the branch-scoped form. A sequential `NNN-slug`
    /// feature is refused **unless** `allow-sequential` is set: the
    /// sequential form is permanent, and a primitive that could delete one
    /// would make an irreversible operation reachable from a typo.
    #[arg(long)]
    pub feature: String,
    /// The upstream feature the content was folded into. It must exist,
    /// and that check is the whole point of the argument — it is what
    /// stops a retirement from stranding content nothing else holds.
    ///
    /// A fold routed into a scenario still names the **feature** here: the
    /// scenario lives inside it, so the feature's existence is what the
    /// check needs to establish.
    #[arg(long)]
    pub fold_target: String,
    /// Permit removing a **sequential** feature directory (spec 052).
    ///
    /// Off by default, which keeps the refusal exactly as it was for every
    /// existing caller. `/{project}:fold` never sets it, so a mistyped
    /// feature name during a fold still meets the refusal unchanged — which
    /// is the protection the refusal exists for, and the reason it is gated
    /// here rather than deleted.
    ///
    /// Consolidation sets it deliberately, having already named both specs
    /// and confirmed the removal with the operator. The flag is not a
    /// weaker refusal; it is the record that a second, explicit decision was
    /// made. The `fold-target` check is untouched and applies to both
    /// callers.
    #[arg(long, default_value_t = false)]
    #[serde(default)]
    pub allow_sequential: bool,
}

/// Result for `retire-feature`.
///
/// `retired: false` is the domain outcome for a directory that was already
/// gone — a re-run of an interrupted fold, not an error. Both refusals (a
/// sequential feature, an absent fold target) are operational errors
/// instead: each means the call should not have been made, and reporting
/// them as an outcome would let a walker continue past a destructive step
/// it had just declined to take.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct RetireFeatureResult {
    /// Whether this call removed the directory. `false` means it was
    /// already absent.
    pub retired: bool,
    /// Repo-relative path of the directory, present either way so a caller
    /// can name what it retired — or what it found already gone.
    pub path: String,
}

// -- invalidate-review ---------------------------------------------------------

/// Args for `invalidate-review`. Resets the review record in a spec's
/// `review.md` to the un-reviewed state, so the pre-`done` gate demands a
/// fresh review.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, clap::Args)]
#[serde(rename_all = "kebab-case")]
pub struct InvalidateReviewArgs {
    /// The feature whose recorded review no longer describes it — the
    /// **upstream** spec on a fold, not the branch-scoped one being
    /// retired.
    #[arg(long)]
    pub feature: String,
}

/// Result for `invalidate-review`.
///
/// `invalidated: false` is the domain outcome for a spec that records no
/// current review: it is already in the state this primitive produces, so a
/// re-run converges rather than halting.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub struct InvalidateReviewResult {
    /// Whether this call reset a recorded review.
    pub invalidated: bool,
    /// Repo-relative path of the `review.md` record, present either way.
    pub path: String,
    /// The `last-run` value that was cleared, so the caller can say what it
    /// invalidated rather than only that it did. Absent when nothing was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_last_run: Option<String>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::{
        AcceptanceCriterion, AnchorReference, CheckRuleIdsArgs, CheckRuleIdsResult, CheckStuckArgs,
        CheckStuckResult, CheckboxToggleResult, Classification, DependencyEdge, DeriveBoundaryArgs,
        DeriveBoundaryResult, Frontmatter, FrontmatterFinding, GateConfirmArgs, GateConfirmResult,
        InboxStanding, InboxState, LintMarkdownArgs, LintMarkdownResult, ListsForm,
        MarkCriterionArgs, MarkTaskArgs, MarkdownViolation, MigrateSessionFileArgs,
        MigrateSessionFileResult, OpenQuestion, PlanFinding, PlanRemoval, PlanSection, PruneAction,
        PruneGate, PruneMode, PrunePlanArgs, PrunePlanResult, PrunePlanSummary, PruneSection,
        PruneTasksArgs, PruneTasksLine, PruneTasksResult, PruneTasksSummary, PruneWalk,
        PruneWalkEntry, ReadSpecArgs, ReadSpecResult, ReadTasksArgs, ReadTasksResult,
        ResolveAnchorArgs, ResolveAnchorResult, RuleCitation, RunGeneratorArgs, RunGeneratorResult,
        ScenarioOpenQuestion, SetStatusArgs, SetStatusResult, SizeSummary, SkipReason,
        SkippedFeature, SpecSection, Subtask, TailCause, Task, TraverseDepsArgs,
        TraverseDepsResult, UnexaminedTail, ValidateFrontmatterArgs, ValidateFrontmatterResult,
        WriteSessionArgs, WriteSessionResult,
    };
    use super::{
        ArtifactFix, ArtifactKind, CheckArtifactSizeArgs, CheckArtifactSizeResult, DecisionsState,
        FixKind, OversizedArtifact, ProjectFileSize, ProjectSizeState, ReadSizeThreshold,
        SizeProjectHalf, SizeSpecHalf, SkippedTarget, ThresholdSource,
    };
    use super::{
        EntryKind, EntryRemoval, EntryReplacement, MoveCandidate, MoveReferrer, ProjectEntry,
        ProjectFile, ProjectFileKind, ProjectFileState, ProjectHome, ProjectSearch,
        PruneProjectArgs, PruneProjectResult, SearchState,
    };

    /// Spec 076: a `dispositions:` map written before the rename reads under
    /// its old names, is serialized under the new ones, and a map carrying a
    /// name and its alias together does not parse.
    #[test]
    fn a_pre_076_dispositions_map_reads_under_its_old_names() {
        use crate::schema::primitives::Dispositions;
        let legacy: Dispositions =
            serde_norway::from_str("fixed: 1\nrouted: 2\ndiscarded: 3\nundispositioned: 4\n")
                .unwrap();
        assert_eq!(
            legacy,
            Dispositions {
                fixed: 1,
                deferred: 2,
                waived: 3,
                undispositioned: 4,
            }
        );
        let rendered = serde_json::to_value(legacy).unwrap();
        assert!(rendered.get("routed").is_none(), "{rendered}");
        assert_eq!(rendered["deferred"], 2);
        let both = serde_norway::from_str::<Dispositions>(
            "fixed: 0\nrouted: 1\ndeferred: 1\nwaived: 0\nundispositioned: 0\n",
        );
        assert!(
            both.is_err(),
            "a name and its alias together must not parse"
        );
    }

    fn round_trip<T>(value: &T) -> T
    where
        T: serde::Serialize + serde::de::DeserializeOwned,
    {
        let text = serde_json::to_string(value).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn read_spec_args_use_kebab_case() {
        let args = ReadSpecArgs {
            feature: "022-deterministic-runtime".into(),
            include_body: true,
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["feature"], "022-deterministic-runtime");
        assert_eq!(value["include-body"], true);
        assert_eq!(round_trip(&args), args);
    }

    #[test]
    fn read_spec_result_round_trip() {
        let result = ReadSpecResult {
            frontmatter: Frontmatter {
                status: "clarified".into(),
                dependencies: vec!["021-runtime-boundary".into()],
                tags: vec![],
                folds_into: None,
                cross_spec_impact: vec![],
            },
            sections: Some(vec![SpecSection {
                heading: "Motivation".into(),
                level: 2,
                body: "…".into(),
            }]),
            sections_count: 1,
            acceptance_criteria: Some(vec![AcceptanceCriterion {
                checked: false,
                text: "A single binary builds…".into(),
                label: None,
            }]),
            acceptance_criteria_count: 1,
            open_questions: Some(vec![OpenQuestion { text: "?".into() }]),
            open_questions_count: 1,
            scenario_open_questions: Some(vec![ScenarioOpenQuestion {
                scenario: "framework-list-dedup".into(),
                file: "framework-list-dedup.md".into(),
                text: "Format argument or separate primitive?".into(),
            }]),
            scenario_open_questions_count: 1,
            scenario_files_unreadable: None,
            scenario_files_unreadable_count: 0,
            path: "specs/022-deterministic-runtime/spec.md".into(),
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert!(value.get("acceptance-criteria").is_some());
        assert!(value.get("open-questions").is_some());
        // The scenario signal is a sibling key, never folded into
        // `open-questions` (spec 046).
        assert_eq!(
            value["scenario-open-questions"][0]["scenario"],
            "framework-list-dedup"
        );
        let fm = &value["frontmatter"];
        assert!(fm.get("dependencies").is_some());
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn read_tasks_round_trip() {
        let result = ReadTasksResult {
            tasks: Some(vec![Task {
                number: "1".into(),
                heading: "Bootstrap".into(),
                subtasks: vec![Subtask {
                    text: "Create Cargo.toml".into(),
                    checked: true,
                }],
                done_when: Some("cargo build succeeds".into()),
                done_when_checked: None,
                phase: None,
            }]),
            tasks_count: 1,
            path: "specs/022-deterministic-runtime/tasks.md".into(),
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["tasks"][0]["done-when"], "cargo build succeeds");
        assert_eq!(value["tasks-count"], 1);
        assert_eq!(value["form"], "inline");
        assert!(value.get("lists-file").is_none());
        // `phase: None` must not surface in the JSON — backward-compat for
        // existing consumers that pre-date the phased read-tasks fix.
        assert!(
            !value["tasks"][0].as_object().unwrap().contains_key("phase"),
            "phase: None should serialize as absent, not null"
        );
        assert_eq!(round_trip(&result), result);
        let args = ReadTasksArgs {
            feature: "022-deterministic-runtime".into(),
        };
        assert_eq!(round_trip(&args), args);
    }

    #[test]
    fn read_tasks_phased_task_carries_phase_metadata() {
        let result = ReadTasksResult {
            tasks: Some(vec![Task {
                number: "1".into(),
                heading: "Wire up".into(),
                subtasks: vec![],
                done_when: None,
                done_when_checked: None,
                phase: Some("Phase A — Bootstrap".into()),
            }]),
            tasks_count: 1,
            path: "specs/022-deterministic-runtime/tasks.md".into(),
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["tasks"][0]["phase"], "Phase A — Bootstrap");
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn mark_task_round_trip() {
        let args = MarkTaskArgs {
            feature: "022-deterministic-runtime".into(),
            task_number: "2".into(),
            subtask_index: 0,
            checked: true,
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["task-number"], "2");
        assert_eq!(value["subtask-index"], 0);
        assert_eq!(round_trip(&args), args);

        let result = CheckboxToggleResult {
            previous: false,
            current: true,
            path: "specs/022-deterministic-runtime/tasks.md".into(),
        };
        assert_eq!(round_trip(&result), result);
    }

    /// A keep-pending summary with every count distinct, so a field mapped
    /// to the wrong one shows.
    fn prune_tasks_summary() -> PruneTasksSummary {
        PruneTasksSummary {
            mode: PruneMode::KeepPending,
            applied: false,
            gate: PruneGate::NotApplicable,
            status: None,
            nothing_to_prune: false,
            removed_count: 1,
            kept_count: 2,
            size_before: SizeSummary {
                lines: 40,
                bytes: 900,
            },
            size_after: SizeSummary {
                lines: 20,
                bytes: 450,
            },
            sections: Some(vec![
                PruneSection {
                    number: "1".into(),
                    heading: "Schema types".into(),
                    phase: Some("Phase A".into()),
                    classification: Classification::Spent,
                    checkbox_total: 2,
                    checkbox_checked: 2,
                    action: PruneAction::Removed,
                },
                PruneSection {
                    number: "2".into(),
                    heading: "Segmentation".into(),
                    phase: Some("Phase A".into()),
                    classification: Classification::Pending,
                    checkbox_total: 3,
                    checkbox_checked: 1,
                    action: PruneAction::Kept,
                },
                PruneSection {
                    number: "3".into(),
                    heading: "Notes".into(),
                    phase: Some("Phase A".into()),
                    classification: Classification::NoCheckbox,
                    checkbox_total: 0,
                    checkbox_checked: 0,
                    action: PruneAction::Kept,
                },
            ]),
            sections_count: 3,
            path: "specs/041-task-pruning/tasks.md".into(),
            unexamined_tail: None,
        }
    }

    #[test]
    fn prune_tasks_round_trip() {
        let args = PruneTasksArgs {
            feature: Some("041-task-pruning".into()),
            all: false,
            reset: false,
            force: false,
            apply: true,
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["feature"], "041-task-pruning");
        assert_eq!(value["reset"], false);
        assert_eq!(value["apply"], true);
        assert_eq!(round_trip(&args), args);

        let summary = prune_tasks_summary();
        let result = PruneTasksResult {
            summary: Some(summary.clone()),
            walk: None,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        // A single-feature result is the summary at the top level, as it has
        // always been on the wire, with no walk key beside it, and its own
        // `form` last.
        let mut expected = serde_json::to_value(&summary).unwrap();
        expected["form"] = "inline".into();
        assert_eq!(value, expected);
        assert_eq!(
            value.as_object().unwrap().keys().next_back().unwrap(),
            "form"
        );
        assert_eq!(value["mode"], "keep-pending");
        assert_eq!(value["gate"], "not-applicable");
        assert_eq!(value["nothing-to-prune"], false);
        assert_eq!(value["removed-count"], 1);
        assert_eq!(value["size-before"]["lines"], 40);
        assert_eq!(value["sections"][0]["classification"], "spent");
        assert_eq!(value["sections"][0]["action"], "removed");
        assert_eq!(value["sections"][1]["classification"], "pending");
        // `status: None` must serialize as absent, not null.
        assert!(!value.as_object().unwrap().contains_key("status"));
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn prune_tasks_walk_round_trip() {
        let summary = prune_tasks_summary();
        // Under `all` the result is the walk alone, each entry a spec's line
        // beside its feature, without the per-section records.
        let walked = PruneTasksResult {
            summary: None,
            walk: Some(PruneWalk {
                examined: 3,
                features: Some(vec![PruneWalkEntry {
                    feature: "041-task-pruning".into(),
                    summary: PruneTasksLine::new(summary, "done".into()),
                }]),
                features_count: 1,
                skipped: Some(vec![SkippedFeature {
                    feature: "042-draft".into(),
                    reason: SkipReason::NoTasksFile,
                }]),
                skipped_count: 1,
                unexamined_count: 0,
            }),
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&walked).unwrap();
        assert_eq!(value["examined"], 3);
        // Every field the line maps, each distinct, so a swapped or dropped
        // mapping in `PruneTasksLine::new` shows.
        assert_eq!(
            value["features"][0],
            serde_json::json!({
                "feature": "041-task-pruning",
                "gate": "not-applicable",
                "status": "done",
                "applied": false,
                "removed-count": 1,
                "kept-count": 2,
                "size-before": { "lines": 40, "bytes": 900 },
                "size-after": { "lines": 20, "bytes": 450 },
                "path": "specs/041-task-pruning/tasks.md",
            })
        );
        assert_eq!(value["skipped"][0]["reason"], "no-tasks-file");
        assert!(!value.as_object().unwrap().contains_key("mode"));
        // Nothing unexamined, nothing new on the wire.
        assert!(!value.as_object().unwrap().contains_key("unexamined-count"));
        assert_eq!(round_trip(&walked), walked);
    }

    /// The summary half carries `unexamined-tail`, the walk half
    /// `unexamined-count`, and no key is shared between them, so each
    /// survives a round trip in its own shape (a shared key would be consumed
    /// by the half deserialized first).
    #[test]
    fn prune_tasks_unexamined_keys_survive_a_round_trip_in_each_shape() {
        let tail = UnexaminedTail {
            from_line: 7,
            cause: TailCause::OpenFence,
        };
        let summary = PruneTasksSummary {
            unexamined_tail: Some(tail),
            ..prune_tasks_summary()
        };
        let single = PruneTasksResult {
            summary: Some(summary.clone()),
            walk: None,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&single).unwrap();
        assert_eq!(
            value["unexamined-tail"],
            serde_json::json!({ "from-line": 7, "cause": "open-fence" })
        );
        assert!(!value.as_object().unwrap().contains_key("unexamined-count"));
        assert_eq!(round_trip(&single), single);

        let walked = PruneTasksResult {
            summary: None,
            walk: Some(PruneWalk {
                examined: 3,
                features: Some(vec![PruneWalkEntry {
                    feature: "041-task-pruning".into(),
                    summary: PruneTasksLine::new(summary, "done".into()),
                }]),
                features_count: 1,
                skipped: Some(Vec::new()),
                skipped_count: 0,
                unexamined_count: 1,
            }),
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&walked).unwrap();
        assert_eq!(value["unexamined-count"], 1);
        assert_eq!(
            value["features"][0]["unexamined-tail"],
            serde_json::json!({ "from-line": 7, "cause": "open-fence" })
        );
        assert!(!value.as_object().unwrap().contains_key("unexamined-tail"));
        assert_eq!(round_trip(&walked), walked);
    }

    #[test]
    fn prune_plan_round_trip() {
        let args = PrunePlanArgs {
            feature: Some("041-task-pruning".into()),
            all: false,
            apply: true,
            remove: vec![PlanRemoval {
                heading: "Implementation notes".into(),
                digest: "ab12".into(),
            }],
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["remove"][0]["heading"], "Implementation notes");
        assert_eq!(round_trip(&args), args);
        // `apply` and `remove` default, so a walker dispatch naming only the
        // feature is a preview.
        let bare: PrunePlanArgs =
            serde_json::from_value(serde_json::json!({"feature": "041-task-pruning"})).unwrap();
        assert!(!bare.apply && bare.remove.is_empty());

        let summary = PrunePlanSummary {
            path: "specs/041-task-pruning/plan.md".into(),
            missing: false,
            status: "done".into(),
            sections_examined: 5,
            sections_count: 1,
            sections: Some(vec![PlanSection {
                heading: "Implementation notes".into(),
                ordinal: 3,
                lines: 3,
                bytes: 42,
                digest: "ab12".into(),
                finding: PlanFinding {
                    family: "plan-record".into(),
                    message: "plan.md §Implementation notes is outside the design record".into(),
                },
                decided: false,
            }]),
            applied: false,
            stale_sections: Vec::new(),
            size_before: SizeSummary {
                lines: 20,
                bytes: 400,
            },
            size_after: SizeSummary {
                lines: 17,
                bytes: 350,
            },
            reopen_required: None,
            unexamined_tail: None,
        };
        let result = PrunePlanResult {
            summary: Some(summary.clone()),
            walk: None,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        let mut expected = serde_json::to_value(&summary).unwrap();
        expected["form"] = "inline".into();
        assert_eq!(value, expected);
        assert_eq!(value["sections"][0]["finding"]["family"], "plan-record");
        assert_eq!(value["stale-sections"], serde_json::json!([]));
        // Not computed is absent, never `false`.
        assert!(!value.as_object().unwrap().contains_key("reopen-required"));
        assert_eq!(round_trip(&result), result);
        // Computed and false is present: a `done` spec's every call says so.
        let computed = PrunePlanResult {
            summary: Some(PrunePlanSummary {
                reopen_required: Some(false),
                ..summary.clone()
            }),
            walk: None,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&computed).unwrap();
        assert_eq!(value["reopen-required"], false);
        assert_eq!(round_trip(&computed), computed);

        let walked = PrunePlanResult {
            summary: None,
            walk: Some(PruneWalk {
                examined: 2,
                features: Some(vec![PruneWalkEntry {
                    feature: "041-task-pruning".into(),
                    summary,
                }]),
                features_count: 1,
                skipped: Some(vec![SkippedFeature {
                    feature: "042-draft".into(),
                    reason: SkipReason::NoPlanFile,
                }]),
                skipped_count: 1,
                unexamined_count: 0,
            }),
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&walked).unwrap();
        assert_eq!(value["features"][0]["status"], "done");
        assert_eq!(value["skipped"][0]["reason"], "no-plan-file");
        assert_eq!(
            serde_json::to_value(SkipReason::ChangedSinceRead).unwrap(),
            "changed-since-read"
        );
        assert_eq!(round_trip(&walked), walked);
    }

    /// `prune-plan`'s two shapes each carry their own unexamined key and
    /// share none (see the `prune-tasks` test of the same name).
    #[test]
    fn prune_plan_unexamined_keys_survive_a_round_trip_in_each_shape() {
        let summary = PrunePlanSummary {
            path: "specs/041-task-pruning/plan.md".into(),
            missing: false,
            status: "done".into(),
            sections_examined: 2,
            sections_count: 0,
            sections: Some(Vec::new()),
            applied: false,
            stale_sections: Vec::new(),
            size_before: SizeSummary {
                lines: 9,
                bytes: 90,
            },
            size_after: SizeSummary {
                lines: 9,
                bytes: 90,
            },
            reopen_required: None,
            unexamined_tail: Some(UnexaminedTail {
                from_line: 4,
                cause: TailCause::OpenComment,
            }),
        };
        let single = PrunePlanResult {
            summary: Some(summary.clone()),
            walk: None,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&single).unwrap();
        assert_eq!(
            value["unexamined-tail"],
            serde_json::json!({ "from-line": 4, "cause": "open-comment" })
        );
        assert!(!value.as_object().unwrap().contains_key("unexamined-count"));
        assert_eq!(round_trip(&single), single);

        let walked = PrunePlanResult {
            summary: None,
            walk: Some(PruneWalk {
                examined: 2,
                features: Some(vec![PruneWalkEntry {
                    feature: "041-task-pruning".into(),
                    summary,
                }]),
                features_count: 1,
                skipped: Some(Vec::new()),
                skipped_count: 0,
                unexamined_count: 1,
            }),
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&walked).unwrap();
        assert_eq!(value["unexamined-count"], 1);
        assert_eq!(
            value["features"][0]["unexamined-tail"]["cause"],
            "open-comment"
        );
        assert!(!value.as_object().unwrap().contains_key("unexamined-tail"));
        assert_eq!(round_trip(&walked), walked);
    }

    /// A wire-form `prune-tasks` or `prune-plan` result, deserialized into
    /// its result type and serialized again, must come back as it went in:
    /// the two flattened halves share no key, so `form` and `lists-file`
    /// survive in the file form (serde's flatten consumes a key a failed half
    /// also names).
    fn assert_wire_round_trips<R>(wire: &serde_json::Value)
    where
        R: serde::Serialize + serde::de::DeserializeOwned,
    {
        let result: R = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(&serde_json::to_value(&result).unwrap(), wire);
    }

    fn size_wire() -> serde_json::Value {
        serde_json::json!({ "lines": 4, "bytes": 90 })
    }

    #[test]
    fn prune_tasks_result_file_form_survives_a_round_trip() {
        let list_file = ".ductus/results/prune-tasks/041-task-pruning/ab12.json";
        for form in ["inline", "file"] {
            let file = form == "file";
            let mut single = serde_json::json!({
                "mode": "keep-pending",
                "applied": false,
                "gate": "not-applicable",
                "nothing-to-prune": false,
                "removed-count": 1,
                "kept-count": 2,
                "size-before": size_wire(),
                "size-after": size_wire(),
                "sections-count": 3,
                "path": "specs/041-task-pruning/tasks.md",
                "form": form,
            });
            let mut walk = serde_json::json!({
                "examined": 3,
                "features-count": 1,
                "skipped-count": 1,
                "form": form,
            });
            if file {
                single["lists-file"] = list_file.into();
                walk["lists-file"] = list_file.into();
            } else {
                single["sections"] = serde_json::json!([]);
                walk["features"] = serde_json::json!([]);
                walk["skipped"] = serde_json::json!([]);
            }
            assert_wire_round_trips::<PruneTasksResult>(&single);
            assert_wire_round_trips::<PruneTasksResult>(&walk);
        }
    }

    #[test]
    fn prune_plan_result_file_form_survives_a_round_trip() {
        let list_file = ".ductus/results/prune-plan/041-task-pruning/ab12.json";
        for form in ["inline", "file"] {
            let file = form == "file";
            let mut single = serde_json::json!({
                "path": "specs/041-task-pruning/plan.md",
                "missing": false,
                "status": "done",
                "sections-examined": 5,
                "sections-count": 1,
                "applied": false,
                "stale-sections": [],
                "size-before": size_wire(),
                "size-after": size_wire(),
                "form": form,
            });
            let mut walk = serde_json::json!({
                "examined": 2,
                "features-count": 1,
                "skipped-count": 1,
                "form": form,
            });
            if file {
                single["lists-file"] = list_file.into();
                walk["lists-file"] = list_file.into();
            } else {
                single["sections"] = serde_json::json!([]);
                walk["features"] = serde_json::json!([]);
                walk["skipped"] = serde_json::json!([]);
            }
            assert_wire_round_trips::<PrunePlanResult>(&single);
            assert_wire_round_trips::<PrunePlanResult>(&walk);
        }
    }

    #[test]
    fn prune_project_args_round_trip() {
        let args = PruneProjectArgs {
            apply: true,
            remove: vec![EntryRemoval {
                path: "AGENTS.md".into(),
                digest: "9f2c".into(),
            }],
            replace: vec![EntryReplacement {
                path: "AGENTS.md".into(),
                digest: "4ab1".into(),
                with: "- a pointer".into(),
            }],
            create: vec![ProjectHome::System],
            replace_json: None,
            move_file: None,
            move_json: None,
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["create"], serde_json::json!(["system"]));
        assert_eq!(value["replace"][0]["with"], "- a pointer");
        assert!(!value.as_object().unwrap().contains_key("move"));
        assert_eq!(round_trip(&args), args);
        // A move goes on the wire as `move`, its referrers defaulting empty.
        let moving: PruneProjectArgs = serde_json::from_value(serde_json::json!({
            "move": {"from": "docs/x.md", "to": ".ductus/docs/agents/x.md"}
        }))
        .unwrap();
        let mv = moving.move_file.clone().unwrap();
        assert_eq!((mv.from.as_str(), mv.referrers.len()), ("docs/x.md", 0));
        assert_eq!(
            serde_json::to_value(&moving).unwrap()["move"]["to"],
            ".ductus/docs/agents/x.md"
        );
        assert_eq!(round_trip(&moving), moving);
        // A dispatch with no arguments is a preview.
        let empty: PruneProjectArgs = serde_json::from_value(serde_json::json!({})).unwrap();
        assert_eq!(empty, PruneProjectArgs::default());
    }

    #[test]
    fn prune_project_round_trip() {
        let result = PruneProjectResult {
            threshold: ReadSizeThreshold {
                bytes: 50_000,
                source: ThresholdSource::Default,
            },
            files: vec![
                ProjectFile {
                    path: "AGENTS.md".into(),
                    kind: ProjectFileKind::Agents,
                    state: ProjectFileState::Present,
                    bytes: Some(131_607),
                    over_limit: Some(true),
                    unexamined_tail: None,
                    part_of: None,
                },
                ProjectFile {
                    path: "specs/system.md".into(),
                    kind: ProjectFileKind::System,
                    state: ProjectFileState::Absent,
                    bytes: None,
                    over_limit: None,
                    unexamined_tail: None,
                    part_of: None,
                },
            ],
            part_files: Some(Vec::new()),
            part_files_count: 0,
            part_findings: Some(Vec::new()),
            part_findings_count: 0,
            parts_unlisted: Some(Vec::new()),
            parts_unlisted_count: 0,
            move_candidates: Some(Vec::new()),
            move_candidates_count: 0,
            form: ListsForm::Inline,
            entries_count: 2,
            lists_file: None,
            entries: Some(vec![
                ProjectEntry {
                    path: "AGENTS.md".into(),
                    section: Some("Gotchas".into()),
                    kind: EntryKind::Item,
                    start_line: 120,
                    end_line: 123,
                    bytes: 412,
                    digest: "9f2c".into(),
                    identifier: None,
                    hits: None,
                },
                ProjectEntry {
                    path: "specs/events.md".into(),
                    section: Some("Event Catalog".into()),
                    kind: EntryKind::Heading,
                    start_line: 40,
                    end_line: 52,
                    bytes: 380,
                    digest: "77d0".into(),
                    identifier: Some("order.created".into()),
                    hits: Some(Vec::new()),
                },
            ]),
            search: Some(ProjectSearch {
                state: SearchState::Ran,
                files_searched: Some(312),
                reason: None,
                outside_project: Some(vec!["docs/linked.md".into()]),
                outside_project_count: Some(1),
                unreadable: Some(Vec::new()),
                unreadable_count: Some(0),
            }),
            move_search: None,
            move_referrers: None,
            move_referrers_count: None,
            applied: false,
            stale_entries: Vec::new(),
            stale_referrers: None,
            created: Vec::new(),
            kept: Vec::new(),
            written: vec!["AGENTS.md".into()],
            refused: vec!["specs/errors.md".into()],
            notices: Vec::new(),
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        // An absent file carries no size, never a zero.
        assert!(!value["files"][1].as_object().unwrap().contains_key("bytes"));
        assert_eq!(value["files"][0]["over-limit"], true);
        // Zero hits from a search that ran is present and empty.
        assert_eq!(value["entries"][1]["hits"], serde_json::json!([]));
        assert!(
            !value["entries"][0]
                .as_object()
                .unwrap()
                .contains_key("hits")
        );
        assert_eq!(value["search"]["files-searched"], 312);
        assert_eq!(value["search"]["outside-project"][0], "docs/linked.md");
        assert_eq!(value["search"]["outside-project-count"], 1);
        assert_eq!(value["refused"], serde_json::json!(["specs/errors.md"]));
        assert_eq!(round_trip(&result), result);
    }

    /// A move's candidate and referrer records keep their wire names, and a
    /// call with no `move` carries none of the move's own fields (spec 087).
    #[test]
    fn a_moves_records_round_trip_and_a_call_without_one_carries_none() {
        let candidate = MoveCandidate {
            path: "docs/x.md".into(),
            linked_from: vec!["AGENTS.md".into()],
        };
        let value = serde_json::to_value(&candidate).unwrap();
        assert_eq!(value["linked-from"][0], "AGENTS.md");
        assert_eq!(round_trip(&candidate), candidate);
        let referrer = MoveReferrer {
            path: "specs/001-x/spec.md".into(),
            occurrences: 2,
        };
        assert_eq!(serde_json::to_value(&referrer).unwrap()["occurrences"], 2);
        assert_eq!(round_trip(&referrer), referrer);
        let result: PruneProjectResult = serde_json::from_value(serde_json::json!({
            "threshold": {"bytes": 50_000, "source": "default"},
            "files": [], "applied": false, "stale-entries": [],
            "created": [], "kept": [],
        }))
        .unwrap();
        let wire = serde_json::to_value(&result).unwrap();
        for key in [
            "move-search",
            "move-referrers",
            "move-referrers-count",
            "stale-referrers",
        ] {
            assert!(!wire.as_object().unwrap().contains_key(key), "{key}");
        }
        assert_eq!(wire["move-candidates-count"], 0);
    }

    /// A project file's record names no project file, and a part's names its
    /// own (spec 087).
    #[test]
    fn a_part_record_names_its_project_file_and_a_project_files_does_not() {
        let record = |part_of: Option<&str>| ProjectFile {
            path: ".ductus/docs/system/storage.md".into(),
            kind: ProjectFileKind::System,
            state: ProjectFileState::Present,
            bytes: Some(104),
            over_limit: Some(false),
            unexamined_tail: None,
            part_of: part_of.map(str::to_string),
        };
        let part = record(Some("specs/system.md"));
        assert_eq!(
            serde_json::to_value(&part).unwrap()["part-of"],
            "specs/system.md"
        );
        assert_eq!(round_trip(&part), part);
        let file = serde_json::to_value(record(None)).unwrap();
        assert!(!file.as_object().unwrap().contains_key("part-of"), "{file}");
    }

    #[test]
    fn check_artifact_size_round_trip() {
        let args = CheckArtifactSizeArgs {
            feature: Some("063-oversized-artifacts-warn-with-a-fix".into()),
            ..Default::default()
        };
        assert_eq!(round_trip(&args), args);
        let staged = CheckArtifactSizeArgs {
            project_files: true,
            staged: true,
            ..Default::default()
        };
        assert_eq!(round_trip(&staged), staged);
        let wire: serde_json::Value = serde_json::to_value(&staged).unwrap();
        assert_eq!(wire["project-files"], true);
        assert!(!wire.as_object().unwrap().contains_key("feature"));

        let result = CheckArtifactSizeResult {
            threshold: ReadSizeThreshold {
                bytes: 120_000,
                source: ThresholdSource::Config,
            },
            examined: 4,
            form: super::ListsForm::Inline,
            oversized_count: 1,
            oversized: Some(vec![OversizedArtifact {
                path: "specs/063/data-model.md".into(),
                kind: ArtifactKind::DataModel,
                bytes: 120_000,
                pages: 3,
                fixes: vec![ArtifactFix {
                    fix: FixKind::Trim,
                    text: "trim it".into(),
                }],
                warning: "w".into(),
                message: "m".into(),
                decided: true,
                decision_key: Some("artifact-size — m".into()),
            }]),
            skipped_count: 1,
            skipped: Some(vec![SkippedTarget {
                family: "artifact-size".into(),
                reason: "artifact-unreadable".into(),
                path: "specs/063/plan.md".into(),
            }]),
            notices_count: 1,
            notices: Some(vec!["n".into()]),
            lists_file: None,
            spec: Some(SizeSpecHalf {
                feature: "063-oversized-artifacts-warn-with-a-fix".into(),
                status: "done".into(),
                decisions: DecisionsState::Read,
                path: "specs/063/spec.md".into(),
            }),
            project: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["threshold"]["source"], "config");
        assert_eq!(value["oversized"][0]["kind"], "data-model");
        assert_eq!(
            value["oversized"][0]["fixes"][0],
            serde_json::json!({"fix": "trim", "text": "trim it"})
        );
        assert_eq!(value["oversized"][0]["decision-key"], "artifact-size — m");
        assert_eq!(value["decisions"], "read");
        assert_eq!(value["form"], "inline");
        for key in ["oversized-count", "skipped-count", "notices-count"] {
            assert_eq!(value[key], 1, "{key}");
        }
        assert!(!value.as_object().unwrap().contains_key("lists-file"));
        assert!(!value.as_object().unwrap().contains_key("project-files"));
        assert_eq!(round_trip(&result), result);

        // Not computed is absent: an undecided artifact has no key.
        let below = CheckArtifactSizeResult {
            threshold: ReadSizeThreshold {
                bytes: 50_000,
                source: ThresholdSource::Default,
            },
            oversized: Some(vec![OversizedArtifact {
                fixes: vec![ArtifactFix {
                    fix: FixKind::Split,
                    text: "split it".into(),
                }],
                decided: false,
                decision_key: None,
                ..result.oversized.as_ref().unwrap()[0].clone()
            }]),
            ..result.clone()
        };
        let value: serde_json::Value = serde_json::to_value(&below).unwrap();
        assert_eq!(value["threshold"]["source"], "default");
        let artifact = value["oversized"][0].as_object().unwrap();
        assert!(!artifact.contains_key("decision-key"));
        assert_eq!(round_trip(&below), below);
    }

    /// Past the read size the three lists leave the result for the file
    /// `lists-file` names, absent rather than null, and their counts stay.
    #[test]
    fn check_artifact_size_round_trip_in_the_file_form() {
        let file = CheckArtifactSizeResult {
            threshold: ReadSizeThreshold {
                bytes: 10,
                source: ThresholdSource::Config,
            },
            examined: 4,
            form: super::ListsForm::File,
            oversized: None,
            oversized_count: 1,
            skipped: None,
            skipped_count: 1,
            notices: None,
            notices_count: 1,
            lists_file: Some(".ductus/results/check-artifact-size/063/a.json".into()),
            spec: Some(SizeSpecHalf {
                feature: "063-oversized-artifacts-warn-with-a-fix".into(),
                status: "in-progress".into(),
                decisions: DecisionsState::Absent,
                path: "specs/063/spec.md".into(),
            }),
            project: None,
        };
        let value: serde_json::Value = serde_json::to_value(&file).unwrap();
        assert_eq!(value["form"], "file");
        assert_eq!(
            value["lists-file"],
            ".ductus/results/check-artifact-size/063/a.json"
        );
        for list in ["oversized", "skipped", "notices"] {
            assert!(value.get(list).is_none(), "{list}");
            assert_eq!(value[format!("{list}-count")], 1, "{list}");
        }
        assert_eq!(round_trip(&file), file);
    }

    #[test]
    fn check_artifact_size_project_half_round_trip() {
        let both = CheckArtifactSizeResult {
            threshold: ReadSizeThreshold {
                bytes: 50_000,
                source: ThresholdSource::Default,
            },
            examined: 1,
            form: super::ListsForm::Inline,
            oversized: Some(vec![]),
            oversized_count: 0,
            skipped: Some(vec![]),
            skipped_count: 0,
            notices: Some(vec![]),
            notices_count: 0,
            lists_file: None,
            spec: None,
            project: Some(SizeProjectHalf {
                project_files: vec![ProjectFileSize {
                    path: "AGENTS.md".into(),
                    kind: ProjectFileKind::Agents,
                    state: ProjectSizeState::Measured,
                    bytes: Some(51_000),
                    head_bytes: Some(50_500),
                    refused: Some(true),
                }],
                parts: Some(vec![super::PartSize {
                    path: ".ductus/docs/system/storage.md".into(),
                    project_file: "specs/system.md".into(),
                    state: ProjectSizeState::Measured,
                    bytes: Some(10),
                    linked: Some(false),
                    head_bytes: None,
                    refused: None,
                }]),
                parts_count: 1,
                part_findings: Some(vec![super::PartFinding {
                    kind: super::PartFindingKind::UnlinkedPart,
                    path: ".ductus/docs/system/storage.md".into(),
                    message: "unlinked".into(),
                }]),
                part_findings_count: Some(1),
                refused: Some(vec!["AGENTS.md".into()]),
                refused_count: Some(1),
            }),
        };
        // The project half carries its own keys and none of the spec half's.
        let value: serde_json::Value = serde_json::to_value(&both).unwrap();
        assert_eq!(value["project-files"][0]["state"], "measured");
        assert_eq!(value["project-files"][0]["head-bytes"], 50_500);
        assert_eq!(value["project-files"][0]["refused"], true);
        assert_eq!(value["parts"][0]["project-file"], "specs/system.md");
        assert_eq!(value["parts"][0]["linked"], false);
        assert_eq!(value["part-findings"][0]["kind"], "unlinked-part");
        assert_eq!(value["part-findings-count"], 1);
        assert_eq!(value["refused"][0], "AGENTS.md");
        assert_eq!(value["refused-count"], 1);
        assert!(!value.as_object().unwrap().contains_key("feature"));
        assert_eq!(round_trip(&both), both);
    }

    #[test]
    fn a_cli_removal_splits_at_the_first_colon() {
        assert_eq!(
            super::parse_plan_removal("ab12:Notes: the second half").unwrap(),
            PlanRemoval {
                heading: "Notes: the second half".into(),
                digest: "ab12".into(),
            }
        );
        assert!(super::parse_plan_removal("no-colon").is_err());
        assert!(super::parse_plan_removal(":heading").is_err());
        assert!(super::parse_plan_removal("ab12:").is_err());
    }

    /// `prune-project --remove <digest>:<path>` splits as `prune-plan`'s does,
    /// and names a path in its refusal.
    #[test]
    fn a_cli_entry_removal_splits_at_the_first_colon() {
        assert_eq!(
            super::parse_entry_removal(" ab12 : specs/system.md:Notes ").unwrap(),
            EntryRemoval {
                path: "specs/system.md:Notes".into(),
                digest: "ab12".into(),
            }
        );
        let err = super::parse_entry_removal("no-colon").unwrap_err();
        assert!(err.contains("<digest>:<path>"), "{err}");
        assert!(super::parse_entry_removal(":specs/system.md").is_err());
        assert!(super::parse_entry_removal("ab12: ").is_err());
    }

    #[test]
    fn mark_criterion_round_trip() {
        let args = MarkCriterionArgs {
            feature: "022-deterministic-runtime".into(),
            criterion_index: Some(3),
            label: None,
            checked: true,
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["criterion-index"], 3);
        assert_eq!(round_trip(&args), args);
    }

    #[test]
    fn set_status_round_trip() {
        let args = SetStatusArgs {
            feature: "022-deterministic-runtime".into(),
            from: "clarified".into(),
            to: "planned".into(),
        };
        assert_eq!(round_trip(&args), args);
        let result = SetStatusResult {
            previous: "clarified".into(),
            current: "planned".into(),
            path: "specs/022-deterministic-runtime/spec.md".into(),
        };
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn derive_boundary_round_trip() {
        let args = DeriveBoundaryArgs {
            feature: "022-deterministic-runtime".into(),
        };
        assert_eq!(round_trip(&args), args);
        let result = DeriveBoundaryResult {
            boundary: Some(vec![
                "specs/022-deterministic-runtime/**".into(),
                "runtime/**".into(),
            ]),
            boundary_count: 2,
            first_commit: "d398083".into(),
            current_head: "6f0f54e".into(),
            guidance: None,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["first-commit"], "d398083");
        assert_eq!(value["current-head"], "6f0f54e");
        // Absent on an ordinary derivation, so no existing consumer or
        // golden sees a new key (scenario derive-boundary-uncommitted-spec-dir).
        assert!(value.get("guidance").is_none());
        assert_eq!(round_trip(&result), result);

        let uncommitted = DeriveBoundaryResult {
            boundary: Some(vec!["specs/022-deterministic-runtime/**".into()]),
            boundary_count: 1,
            first_commit: String::new(),
            current_head: "6f0f54e".into(),
            guidance: Some("commit the spec directory".into()),
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&uncommitted).unwrap();
        assert_eq!(value["guidance"], "commit the spec directory");
        assert_eq!(round_trip(&uncommitted), uncommitted);
    }

    #[test]
    fn check_stuck_round_trip() {
        let args = CheckStuckArgs {
            feature: "022-deterministic-runtime".into(),
            threshold: 10,
        };
        assert_eq!(round_trip(&args), args);
        let result = CheckStuckResult {
            commit_count: 3,
            stuck: false,
            since_sha: "abcdef0".into(),
            threshold: 10,
            guidance: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["commit-count"], 3);
        assert_eq!(value["since-sha"], "abcdef0");
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn validate_frontmatter_round_trip() {
        let args = ValidateFrontmatterArgs {
            path: "specs/022-deterministic-runtime/spec.md".into(),
        };
        assert_eq!(round_trip(&args), args);
        let result = ValidateFrontmatterResult {
            findings: Some(vec![FrontmatterFinding {
                severity: crate::schema::severity::AnalyzeSeverity::Blocking,
                field: "status".into(),
                message: "unknown status".into(),
            }]),
            findings_count: 1,
            clean: false,
            form: ListsForm::Inline,
            lists_file: None,
        };
        assert_eq!(round_trip(&result), result);
        // The file form drops the list and names the file; its count stays.
        let moved = ValidateFrontmatterResult {
            findings: None,
            lists_file: Some(".ductus/results/validate-frontmatter/spec/h.json".into()),
            form: ListsForm::File,
            ..result
        };
        let value: serde_json::Value = serde_json::to_value(&moved).unwrap();
        assert!(value.get("findings").is_none(), "{value}");
        assert_eq!(value["findings-count"], 1);
        assert_eq!(value["form"], "file");
        assert_eq!(round_trip(&moved), moved);
    }

    #[test]
    fn resolve_anchor_round_trip() {
        let args = ResolveAnchorArgs {
            path: "framework/constitution.md".into(),
            markers_path: None,
        };
        assert_eq!(round_trip(&args), args);
        let result = ResolveAnchorResult {
            references_count: 2,
            references: Some(vec![
                AnchorReference {
                    anchor: "runtime-boundary".into(),
                    line: 459,
                    resolved: true,
                    kind: "markers".into(),
                    unjudged: None,
                    wrapped: false,
                    path: None,
                },
                AnchorReference {
                    anchor: "Workflow".into(),
                    line: 12,
                    resolved: true,
                    kind: "qualified".into(),
                    unjudged: Some("anchor-target-unjudgeable".into()),
                    wrapped: false,
                    path: None,
                },
            ]),
            unresolved: Some(vec![]),
            unresolved_count: 0,
            qualified: 1,
            intra_document: 0,
            cross_document: 0,
            anchor_target_unjudgeable: 1,
            anchor_target_unreadable: 0,
            quoted_heading: 0,
            wrapped: 0,
            scenarios_examined: None,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["qualified"], 1);
        assert_eq!(value["intra-document"], 0);
        assert_eq!(value["cross-document"], 0);
        assert_eq!(value["references"][1]["kind"], "qualified");
        assert_eq!(
            value["references"][1]["unjudged"],
            "anchor-target-unjudgeable"
        );
        assert!(value["references"][0].get("unjudged").is_none());
        assert_eq!(value["anchor-target-unjudgeable"], 1);
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn traverse_deps_round_trip() {
        let args = TraverseDepsArgs {
            feature: "022-deterministic-runtime".into(),
        };
        assert_eq!(round_trip(&args), args);
        let result = TraverseDepsResult {
            dependencies: Some(vec![DependencyEdge {
                feature: "021-runtime-boundary".into(),
                exists: true,
                status: "done".into(),
                compatible: true,
            }]),
            dependencies_count: 1,
            compatible: true,
            cycles: Some(Vec::new()),
            cycles_count: 0,
            form: ListsForm::Inline,
            lists_file: None,
        };
        assert_eq!(round_trip(&result), result);
        // Cycle-bearing payload round-trips with the new field populated.
        let with_cycles = TraverseDepsResult {
            dependencies: Some(vec![DependencyEdge {
                feature: "100-a".into(),
                exists: true,
                status: "planned".into(),
                compatible: true,
            }]),
            dependencies_count: 1,
            compatible: false,
            cycles: Some(vec![vec!["100-a".into(), "101-b".into()]]),
            cycles_count: 1,
            form: ListsForm::Inline,
            lists_file: None,
        };
        assert_eq!(round_trip(&with_cycles), with_cycles);
    }

    #[test]
    fn check_rule_ids_round_trip() {
        let args = CheckRuleIdsArgs {
            path: "specs/022-deterministic-runtime/spec.md".into(),
            rule_files: vec!["framework/rules/security-backend.md".into()],
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(
            value["rule-files"][0],
            "framework/rules/security-backend.md"
        );
        assert_eq!(round_trip(&args), args);
        let result = CheckRuleIdsResult {
            citations: Some(vec![RuleCitation {
                rule_id: "SEC-AUTH-001".into(),
                found: true,
                deprecated: false,
                retired: false,
                not_installed: false,
            }]),
            citations_count: 1,
            missing: Some(vec![]),
            missing_count: 0,
            deprecated: Some(vec![]),
            deprecated_count: 0,
            retired: None,
            retired_count: 0,
            not_installed: None,
            not_installed_count: 0,
            examined: 1,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["citations"][0]["rule-id"], "SEC-AUTH-001");
        assert_eq!(value["examined"], 1, "the denominator is serialized");
        assert_eq!(value["citations-count"], 1);
        // Omitted when empty: the retired state and its count, and the flag
        // on a citation that is not one.
        assert!(value.get("retired").is_none(), "{value}");
        assert!(value.get("retired-count").is_none(), "{value}");
        assert!(value["citations"][0].get("retired").is_none(), "{value}");
        assert_eq!(round_trip(&result), result);

        // The retired state is in the JSON the host reads: the citation's
        // flag, the list and its count, so a serde attribute that drops one
        // fails here (spec 067 scenario `a-record-cites-a-removed-rule`).
        let retired = CheckRuleIdsResult {
            citations: Some(vec![RuleCitation {
                rule_id: "BE-OLD-005".into(),
                found: false,
                deprecated: false,
                retired: true,
                not_installed: false,
            }]),
            retired: Some(vec!["BE-OLD-005".into()]),
            retired_count: 1,
            ..result
        };
        let value: serde_json::Value = serde_json::to_value(&retired).unwrap();
        assert_eq!(value["citations"][0]["retired"], true);
        assert_eq!(value["retired"][0], "BE-OLD-005");
        assert_eq!(value["retired-count"], 1);
        assert_eq!(round_trip(&retired), retired);
    }

    #[test]
    fn run_generator_round_trip() {
        let args = RunGeneratorArgs {
            script: "scripts/gen-spec-deps.sh".into(),
        };
        assert_eq!(round_trip(&args), args);
        let result = RunGeneratorResult {
            drift: false,
            stdout: "ok\n".into(),
            stderr: String::new(),
            exit_code: 0,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["exit-code"], 0);
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn lint_markdown_round_trip() {
        let args = LintMarkdownArgs {
            paths: vec!["framework/constitution.md".into()],
            fix: false,
        };
        assert_eq!(round_trip(&args), args);
        let result = LintMarkdownResult {
            violations: Some(vec![MarkdownViolation {
                path: "README.md".into(),
                line: 17,
                rule: "MD013".into(),
                message: "Line length".into(),
            }]),
            violations_count: 1,
            clean: false,
            exit_code: 1,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["exit-code"], 1);
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn gate_confirm_round_trip() {
        let args = GateConfirmArgs {
            gate: "plan-finalize-status".into(),
            prompt: "Advance status from clarified to planned?".into(),
        };
        assert_eq!(round_trip(&args), args);
        let result = GateConfirmResult { confirmed: true };
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn extract_archive_round_trip() {
        use super::{ExtractArchiveArgs, ExtractArchiveResult};
        let args = ExtractArchiveArgs {
            archive: "/tmp/ductus.tar.gz".into(),
            dest: "/tmp/out".into(),
            format: Some("tar-gz".into()),
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["archive"], "/tmp/ductus.tar.gz");
        assert_eq!(value["dest"], "/tmp/out");
        assert_eq!(value["format"], "tar-gz");
        assert_eq!(round_trip(&args), args);

        let result = ExtractArchiveResult {
            dest: "/tmp/out".into(),
            files: vec!["a.txt".into(), "dir/b.txt".into()],
            count: 2,
            format: "tar-gz".into(),
        };
        let r_value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(r_value["count"], 2);
        assert_eq!(r_value["files"][1], "dir/b.txt");
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn merge_managed_block_round_trip() {
        use super::{MergeManagedBlockArgs, MergeManagedBlockResult};
        let args = MergeManagedBlockArgs {
            path: ".gitignore".into(),
            block: ".claude/\nspecs/.cache/".into(),
            marker: Some("ductus-managed".into()),
            marker_style: Some("line-prefix".into()),
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["marker-style"], "line-prefix");
        assert_eq!(value["marker"], "ductus-managed");
        assert_eq!(round_trip(&args), args);

        // marker_style omitted serializes without the field.
        let args_default_style = MergeManagedBlockArgs {
            path: "CLAUDE.md".into(),
            block: "x".into(),
            marker: None,
            marker_style: None,
        };
        let v: serde_json::Value = serde_json::to_value(&args_default_style).unwrap();
        assert!(!v.as_object().unwrap().contains_key("marker-style"));
        assert!(!v.as_object().unwrap().contains_key("marker"));

        let result = MergeManagedBlockResult {
            path: ".gitignore".into(),
            action: "inserted".into(),
            marker: "ductus-managed".into(),
            marker_style: "line-prefix".into(),
            dedup_removed: Some(2),
            dedup_removed_lines: Some(vec![".claude/".into(), "*.sqlite".into()]),
        };
        let r_value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(r_value["marker-style"], "line-prefix");
        assert_eq!(r_value["dedup-removed"], 2);
        assert_eq!(round_trip(&result), result);

        // html-comment shape: dedup fields are absent from JSON when None.
        let html_result = MergeManagedBlockResult {
            path: "CLAUDE.md".into(),
            action: "updated".into(),
            marker: "ductus-managed".into(),
            marker_style: "html-comment".into(),
            dedup_removed: None,
            dedup_removed_lines: None,
        };
        let v: serde_json::Value = serde_json::to_value(&html_result).unwrap();
        assert!(!v.as_object().unwrap().contains_key("dedup-removed"));
        assert!(!v.as_object().unwrap().contains_key("dedup-removed-lines"));
    }

    #[test]
    fn merge_permissions_round_trip() {
        use super::{MergePermissionsArgs, MergePermissionsResult};
        let args = MergePermissionsArgs {
            path: ".claude/settings.local.json".into(),
            allow: vec!["Bash(ls *)".into(), "Edit".into()],
            deny: vec!["Bash(rm -rf *)".into()],
            revoke: vec!["Write(.ductus/session.toml)".into()],
            canonical: true,
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["path"], ".claude/settings.local.json");
        assert_eq!(value["canonical"], true);
        assert_eq!(value["allow"][0], "Bash(ls *)");
        assert_eq!(value["revoke"][0], "Write(.ductus/session.toml)");
        assert_eq!(round_trip(&args), args);

        // The caller supplies the path; the runtime does not hardcode
        // `.claude/settings.local.json`.
        let other_args = MergePermissionsArgs {
            path: ".claude/settings.json".into(),
            allow: vec![],
            deny: vec![],
            revoke: vec![],
            canonical: false,
        };
        let v: serde_json::Value = serde_json::to_value(&other_args).unwrap();
        assert_eq!(v["path"], ".claude/settings.json");

        let result = MergePermissionsResult {
            path: ".claude/settings.local.json".into(),
            action: "updated".into(),
            allow_added: 2,
            allow_deduped: 1,
            allow_revoked: 3,
            revoked: vec!["Write(.ductus/session.toml)".into()],
            deny_added: 0,
            deny_deduped: 0,
            directories_added: vec!["/repo/specs".into()],
        };
        let r_value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(r_value["allow-added"], 2);
        assert_eq!(r_value["allow-deduped"], 1);
        // Kebab-case on the wire, matching every sibling count.
        assert_eq!(r_value["allow-revoked"], 3);
        assert_eq!(r_value["revoked"][0], "Write(.ductus/session.toml)");
        assert_eq!(r_value["directories-added"][0], "/repo/specs");
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn enforce_manifest_round_trip() {
        use super::{EnforceManifestArgs, EnforceManifestResult};
        let args = EnforceManifestArgs {
            expected_json: None,
            pinned_json: None,
            directory: ".claude/commands/acme".into(),
            expected: vec!["status.md".into(), "target.md".into()],
            pinned: vec!["adopter-custom.md".into()],
            recursive: false,
            glob_include: Some("*.md".into()),
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["directory"], ".claude/commands/acme");
        assert_eq!(value["expected"][0], "status.md");
        assert_eq!(value["glob-include"], "*.md");
        assert_eq!(round_trip(&args), args);

        // glob_include omitted serializes without the field.
        let args_default_glob = EnforceManifestArgs {
            expected_json: None,
            pinned_json: None,
            directory: "x".into(),
            expected: vec![],
            pinned: vec![],
            recursive: true,
            glob_include: None,
        };
        let v: serde_json::Value = serde_json::to_value(&args_default_glob).unwrap();
        assert!(!v.as_object().unwrap().contains_key("glob-include"));
        assert_eq!(v["recursive"], true);

        let result = EnforceManifestResult {
            removed: vec!["legacy.md".into()],
            kept: vec!["status.md".into()],
            pinned_kept: vec!["adopter-custom.md".into()],
        };
        let r_value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(r_value["pinned-kept"][0], "adopter-custom.md");
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn apply_manifest_round_trip() {
        use super::{ApplyManifestArgs, ApplyManifestResult, ManifestEntry, ManifestEntryResult};
        use std::collections::BTreeMap;
        let mut subs = BTreeMap::new();
        subs.insert("project".into(), "acme".into());
        let args = ApplyManifestArgs {
            entries_json: None,
            pinned_json: None,
            substitutions_json: None,
            source_root: "/tmp/staging".into(),
            target_root: "/tmp/project".into(),
            entries: vec![
                ManifestEntry {
                    source: "framework/commands/status.md".into(),
                    dest: "framework/commands/status.md".into(),
                    strategy: "update".into(),
                    keep_literals: None,
                    tool_search_line: false,
                },
                ManifestEntry {
                    source: "ductus.md".into(),
                    dest: ".claude/commands/acme/ductus.md".into(),
                    strategy: "update".into(),
                    keep_literals: Some(vec!["project".into(), "cli-config-dir".into()]),
                    tool_search_line: false,
                },
            ],
            pinned: vec!["AGENTS.md".into()],
            substitutions: subs,
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["source-root"], "/tmp/staging");
        assert_eq!(value["target-root"], "/tmp/project");
        assert_eq!(value["entries"][0]["strategy"], "update");
        assert_eq!(value["entries"][1]["keep-literals"][0], "project");
        // keep-literals omitted on the first entry should not serialize.
        assert!(
            value["entries"][0]
                .as_object()
                .unwrap()
                .get("keep-literals")
                .is_none()
        );
        assert_eq!(round_trip(&args), args);

        let result = ApplyManifestResult {
            entries: vec![
                ManifestEntryResult {
                    source: "framework/commands/status.md".into(),
                    dest: "framework/commands/status.md".into(),
                    action: "created".into(),
                    substitutions_applied: Some(3),
                },
                ManifestEntryResult {
                    source: "framework/templates/spec/spec.md".into(),
                    dest: "specs/templates/spec.md".into(),
                    action: "skipped-pinned".into(),
                    substitutions_applied: None,
                },
            ],
            created: 1,
            updated: 0,
            unchanged: 0,
            skipped_exists: 0,
            skipped_pinned: 1,
            source_missing: 0,
            substitutions_applied: 3,
            entries_substituted: 1,
            modes_kept: vec![],
        };
        let r_value: serde_json::Value = serde_json::to_value(&result).unwrap();
        // An empty `modes-kept` is omitted, so a result that kept no mode
        // reads exactly as one written before the field existed.
        assert!(r_value.get("modes-kept").is_none());
        assert_eq!(r_value["skipped-pinned"], 1);
        assert_eq!(r_value["source-missing"], 0);
        assert_eq!(r_value["entries"][0]["action"], "created");
        assert_eq!(r_value["substitutions-applied"], 3);
        assert_eq!(r_value["entries-substituted"], 1);
        assert_eq!(r_value["entries"][0]["substitutions-applied"], 3);
        // A `None` count must be absent rather than serialized as 0 — the
        // whole point of the field is that the two do not read alike.
        assert!(
            r_value["entries"][1]
                .as_object()
                .unwrap()
                .get("substitutions-applied")
                .is_none()
        );
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn fetch_archive_round_trip() {
        use super::{FetchArchiveArgs, FetchArchiveResult};
        let args = FetchArchiveArgs {
            url: "https://example.test/ductus-0.2.0.tar.gz".into(),
            sha256_url: Some("https://example.test/ductus-0.2.0.tar.gz.sha256".into()),
            archive: "/tmp/ductus.tar.gz".into(),
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(
            value["sha256-url"],
            "https://example.test/ductus-0.2.0.tar.gz.sha256"
        );
        assert_eq!(value["archive"], "/tmp/ductus.tar.gz");
        assert_eq!(round_trip(&args), args);

        // Absent sha256_url omits the field entirely.
        let args_no_sidecar = FetchArchiveArgs {
            url: "https://example.test/main.tar.gz".into(),
            sha256_url: None,
            archive: "/tmp/main.tar.gz".into(),
        };
        let v: serde_json::Value = serde_json::to_value(&args_no_sidecar).unwrap();
        assert!(!v.as_object().unwrap().contains_key("sha256-url"));
        assert_eq!(round_trip(&args_no_sidecar), args_no_sidecar);

        let result = FetchArchiveResult {
            path: "/tmp/ductus.tar.gz".into(),
            sha256: "abc123".into(),
            verified: true,
            bytes: 12345,
        };
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn migrate_session_file_round_trip() {
        let args = MigrateSessionFileArgs {
            legacy_path: ".claude/gov-session.json".into(),
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["legacy-path"], ".claude/gov-session.json");
        assert_eq!(round_trip(&args), args);

        // Adopter on a non-`gov` project name:
        let acme_args = MigrateSessionFileArgs {
            legacy_path: ".claude/acme-session.json".into(),
        };
        let v: serde_json::Value = serde_json::to_value(&acme_args).unwrap();
        assert_eq!(v["legacy-path"], ".claude/acme-session.json");

        let result = MigrateSessionFileResult {
            source: ".claude/gov-session.json".into(),
            dest: ".ductus/session.toml".into(),
            action: "migrated".into(),
            legacy_deleted: true,
        };
        let r_value: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(r_value["source"], ".claude/gov-session.json");
        assert_eq!(r_value["dest"], ".ductus/session.toml");
        assert_eq!(r_value["action"], "migrated");
        assert_eq!(r_value["legacy-deleted"], true);
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn write_session_round_trip() {
        let args = WriteSessionArgs {
            feature: Some("022-deterministic-runtime".into()),
            path: Some("specs/022-deterministic-runtime".into()),
            scenario: Some("write-session-primitive".into()),
            scenario_path: Some(
                "specs/022-deterministic-runtime/scenarios/write-session-primitive.md".into(),
            ),
            cli_config_dir: None,
            clear: false,
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        // CLI/MCP args remain kebab-case to match every other primitive.
        assert_eq!(value["feature"], "022-deterministic-runtime");
        assert_eq!(value["path"], "specs/022-deterministic-runtime");
        assert_eq!(value["scenario"], "write-session-primitive");
        assert_eq!(
            value["scenario-path"],
            "specs/022-deterministic-runtime/scenarios/write-session-primitive.md"
        );
        assert_eq!(round_trip(&args), args);

        // Host-config write: only `cli-config-dir` set; the target fields
        // are absent.
        let args_host = WriteSessionArgs {
            feature: None,
            path: None,
            scenario: None,
            scenario_path: None,
            cli_config_dir: Some(".pi".into()),
            clear: false,
        };
        let vh: serde_json::Value = serde_json::to_value(&args_host).unwrap();
        let objh = vh.as_object().unwrap();
        assert!(!objh.contains_key("feature"));
        assert_eq!(vh["cli-config-dir"], ".pi");
        assert_eq!(round_trip(&args_host), args_host);

        // Absent scenario + scenario-path omit both fields.
        let args_no_scenario = WriteSessionArgs {
            feature: Some("002-target".into()),
            path: Some("specs/002-target".into()),
            scenario: None,
            scenario_path: None,
            cli_config_dir: None,
            clear: false,
        };
        let v: serde_json::Value = serde_json::to_value(&args_no_scenario).unwrap();
        let obj = v.as_object().unwrap();
        assert!(!obj.contains_key("scenario"));
        assert!(!obj.contains_key("scenario-path"));
        assert_eq!(round_trip(&args_no_scenario), args_no_scenario);

        // Clear write: only `clear` set; `clear` serializes as a plain
        // boolean and an absent `clear` key deserializes to `false`
        // (backward compatibility for pre-clear callers).
        let args_clear = WriteSessionArgs {
            feature: None,
            path: None,
            scenario: None,
            scenario_path: None,
            cli_config_dir: None,
            clear: true,
        };
        let vc: serde_json::Value = serde_json::to_value(&args_clear).unwrap();
        assert_eq!(vc["clear"], true);
        assert_eq!(round_trip(&args_clear), args_clear);
        let legacy: WriteSessionArgs = serde_json::from_str("{}").unwrap();
        assert!(!legacy.clear, "absent `clear` defaults to false");

        let result = WriteSessionResult {
            path: ".ductus/session.toml".into(),
            created: true,
            identity: None,
            own_path: None,
            peers: Vec::new(),
            expired: Vec::new(),
            unreadable: Vec::new(),
            notices: Vec::new(),
        };
        assert_eq!(round_trip(&result), result);
        // An unidentified write keeps the pre-062 wire shape exactly.
        assert_eq!(
            serde_json::to_value(&result).unwrap(),
            serde_json::json!({ "path": ".ductus/session.toml", "created": true })
        );

        let identified = WriteSessionResult {
            identity: Some("review".into()),
            own_path: Some(".ductus/sessions/review.toml".into()),
            peers: vec![super::SessionPeer {
                session: "claude-code:3f2a9c1d".into(),
                feature: "055-a".into(),
                scenario: None,
                last_used: Some("2026-09-29T12:00:00Z".into()),
            }],
            expired: vec!["old".into()],
            unreadable: vec![".ductus/sessions/broken.toml".into()],
            ..result
        };
        assert_eq!(round_trip(&identified), identified);
    }

    #[test]
    fn resolve_feature_round_trip() {
        use super::{
            ResolveFeatureArgs, ResolveFeatureOutcome, ResolveFeatureResult, ResolvedScenario,
        };
        let args = ResolveFeatureArgs {
            identifier: "22".into(),
            scenario: Some("scaffolding-primitives".into()),
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["identifier"], "22");
        assert_eq!(value["scenario"], "scaffolding-primitives");
        assert_eq!(round_trip(&args), args);

        // Absent scenario omits the field.
        let bare = ResolveFeatureArgs {
            identifier: "runtime".into(),
            scenario: None,
        };
        let v: serde_json::Value = serde_json::to_value(&bare).unwrap();
        assert!(!v.as_object().unwrap().contains_key("scenario"));

        let resolved = ResolveFeatureResult {
            outcome: ResolveFeatureOutcome::Resolved,
            feature: Some("022-deterministic-runtime".into()),
            path: Some("specs/022-deterministic-runtime".into()),
            status: Some("in-progress".into()),
            candidates: vec![],
            scenario: Some(ResolvedScenario {
                slug: "scaffolding-primitives".into(),
                path: "specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md".into(),
                exists: true,
                section: "Follow-on scenarios".into(),
            }),
            unread: Vec::new(),
        };
        let rv: serde_json::Value = serde_json::to_value(&resolved).unwrap();
        assert_eq!(rv["outcome"], "resolved");
        assert_eq!(rv["scenario"]["exists"], true);
        assert_eq!(rv["scenario"]["section"], "Follow-on scenarios");
        assert_eq!(round_trip(&resolved), resolved);

        // Ambiguous carries the sorted candidate list; the resolved-only
        // fields serialize as absent, not null.
        let ambiguous = ResolveFeatureResult {
            outcome: ResolveFeatureOutcome::Ambiguous,
            feature: None,
            path: None,
            status: None,
            candidates: vec!["001-a-runtime".into(), "002-b-runtime".into()],
            scenario: None,
            unread: Vec::new(),
        };
        let av: serde_json::Value = serde_json::to_value(&ambiguous).unwrap();
        assert_eq!(av["outcome"], "ambiguous");
        assert_eq!(av["candidates"][0], "001-a-runtime");
        let obj = av.as_object().unwrap();
        assert!(!obj.contains_key("feature"));
        assert!(!obj.contains_key("status"));
        assert_eq!(round_trip(&ambiguous), ambiguous);

        let not_found = ResolveFeatureResult {
            outcome: ResolveFeatureOutcome::NotFound,
            feature: None,
            path: None,
            status: None,
            candidates: vec![],
            scenario: None,
            unread: Vec::new(),
        };
        let nv: serde_json::Value = serde_json::to_value(&not_found).unwrap();
        assert_eq!(nv["outcome"], "not-found");
        assert_eq!(round_trip(&not_found), not_found);
    }

    #[test]
    fn create_feature_round_trip() {
        use super::{CreateFeatureArgs, CreateFeatureResult};
        let args = CreateFeatureArgs {
            title: "Deterministic Runtime!".into(),
            branch_id: None,
            fold_into: None,
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["title"], "Deterministic Runtime!");
        // The branch-scoped arguments are absent from a sequential
        // request, not null: an adopter's stored payload predates them.
        assert!(!value.as_object().unwrap().contains_key("branch-id"));
        assert!(!value.as_object().unwrap().contains_key("fold-into"));
        assert_eq!(round_trip(&args), args);

        let branch_args = CreateFeatureArgs {
            title: "Staged Change".into(),
            branch_id: Some("proj-1111".into()),
            fold_into: Some("022-deterministic-runtime".into()),
        };
        let bv: serde_json::Value = serde_json::to_value(&branch_args).unwrap();
        assert_eq!(bv["branch-id"], "proj-1111");
        assert_eq!(bv["fold-into"], "022-deterministic-runtime");
        assert_eq!(round_trip(&branch_args), branch_args);

        let result = CreateFeatureResult {
            created: true,
            feature: "043-deterministic-runtime".into(),
            path: "specs/043-deterministic-runtime".into(),
            template: Some("framework/templates/spec/spec.md".into()),
            identifier: None,
        };
        let rv: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(rv["created"], true);
        assert_eq!(rv["template"], "framework/templates/spec/spec.md");
        assert_eq!(round_trip(&result), result);

        // Refusal outcome: template absent from the JSON, not null.
        let refused = CreateFeatureResult {
            created: false,
            feature: "043-deterministic-runtime".into(),
            path: "specs/043-deterministic-runtime".into(),
            template: None,
            identifier: None,
        };
        let fv: serde_json::Value = serde_json::to_value(&refused).unwrap();
        assert!(!fv.as_object().unwrap().contains_key("template"));
        assert_eq!(round_trip(&refused), refused);
    }

    #[test]
    fn create_plan_artifacts_round_trip() {
        use super::{
            CreatePlanArtifactsArgs, CreatePlanArtifactsResult, PlanArtifact, PlanArtifactAction,
        };
        let args = CreatePlanArtifactsArgs {
            feature: "042-widget".into(),
            include_data_model: true,
            overwrite: false,
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(value["feature"], "042-widget");
        assert_eq!(value["include-data-model"], true);
        assert_eq!(value["overwrite"], false);
        assert_eq!(round_trip(&args), args);

        // Booleans default false when omitted (host sends only `feature`).
        let minimal: CreatePlanArtifactsArgs =
            serde_json::from_value(serde_json::json!({"feature": "042-widget"})).unwrap();
        assert!(!minimal.include_data_model);
        assert!(!minimal.overwrite);

        let result = CreatePlanArtifactsResult {
            path: "specs/042-widget".into(),
            artifacts: vec![
                PlanArtifact {
                    file: "plan.md".into(),
                    path: "specs/042-widget/plan.md".into(),
                    action: PlanArtifactAction::Created,
                    template: Some("specs/templates/plan.md".into()),
                },
                PlanArtifact {
                    file: "tasks.md".into(),
                    path: "specs/042-widget/tasks.md".into(),
                    action: PlanArtifactAction::Kept,
                    template: None,
                },
            ],
        };
        let rv: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(rv["artifacts"][0]["action"], "created");
        assert_eq!(rv["artifacts"][1]["action"], "kept");
        // `template` is absent from the JSON on kept, not null.
        let kept = rv["artifacts"][1].as_object().unwrap();
        assert!(!kept.contains_key("template"));
        assert_eq!(round_trip(&result), result);

        let replaced: serde_json::Value =
            serde_json::to_value(PlanArtifactAction::Replaced).unwrap();
        assert_eq!(replaced, "replaced");
    }

    #[test]
    fn check_review_gate_round_trip() {
        use super::{CheckReviewGateArgs, CheckReviewGateResult, ListsForm, ReviewGateBlock};
        let args = CheckReviewGateArgs {
            feature: "042-widget".into(),
        };
        assert_eq!(round_trip(&args), args);

        let passed = CheckReviewGateResult {
            passed: true,
            blocked_by: None,
            message: None,
            guidance: None,
            violations: Some(vec![]),
            violations_count: 0,
            cross_spec_impact: None,
            cross_spec_impact_count: 0,
            analyze_stale_paths: None,
            analyze_stale_paths_count: 0,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let pv: serde_json::Value = serde_json::to_value(&passed).unwrap();
        // Options are absent from the JSON on pass, not null.
        let obj = pv.as_object().unwrap();
        assert!(!obj.contains_key("blocked-by"));
        assert!(!obj.contains_key("message"));
        assert!(!obj.contains_key("guidance"));
        // An undeclared obligation is absent from the payload, not an empty
        // array: absence is never a finding, so it renders as nothing at all.
        assert!(!obj.contains_key("cross-spec-impact"));
        assert_eq!(round_trip(&passed), passed);

        let blocked = CheckReviewGateResult {
            passed: false,
            blocked_by: Some(ReviewGateBlock::MustViolations),
            message: Some(
                "blocked: spec has 3 MUST violation(s) — see specs/042-widget/review.md".into(),
            ),
            guidance: Some("Resolve the violations and re-run /ductus:review".into()),
            violations: Some(vec![]),
            violations_count: 0,
            cross_spec_impact: None,
            cross_spec_impact_count: 0,
            analyze_stale_paths: None,
            analyze_stale_paths_count: 0,
            form: ListsForm::Inline,
            lists_file: None,
        };
        let bv: serde_json::Value = serde_json::to_value(&blocked).unwrap();
        assert_eq!(bv["blocked-by"], "must-violations");
        assert_eq!(round_trip(&blocked), blocked);

        let lint: serde_json::Value = serde_json::to_value(ReviewGateBlock::MarkdownLint).unwrap();
        assert_eq!(lint, "markdown-lint");
        let unreviewed: serde_json::Value =
            serde_json::to_value(ReviewGateBlock::NotReviewed).unwrap();
        assert_eq!(unreviewed, "not-reviewed");
    }

    #[test]
    fn append_question_round_trip() {
        use super::{AppendQuestionArgs, AppendQuestionResult};
        let args = AppendQuestionArgs {
            feature: "042-widget".into(),
            question: "Should rate limits be configurable per tenant?".into(),
            scenario: None,
        };
        let av: serde_json::Value = serde_json::to_value(&args).unwrap();
        // Absent scenario is omitted from the JSON, not null.
        assert!(!av.as_object().unwrap().contains_key("scenario"));
        assert_eq!(round_trip(&args), args);

        let scenario_target = AppendQuestionArgs {
            scenario: Some("retry-on-timeout".into()),
            ..args
        };
        let sv: serde_json::Value = serde_json::to_value(&scenario_target).unwrap();
        assert_eq!(sv["scenario"], "retry-on-timeout");
        assert_eq!(round_trip(&scenario_target), scenario_target);

        let appended = AppendQuestionResult {
            path: "specs/042-widget/spec.md".into(),
            appended: true,
            duplicate_of: None,
            section_created: false,
            status_reverted: true,
            previous_status: Some("planned".into()),
        };
        let rv: serde_json::Value = serde_json::to_value(&appended).unwrap();
        assert_eq!(rv["status-reverted"], true);
        assert_eq!(rv["previous-status"], "planned");
        assert!(!rv.as_object().unwrap().contains_key("duplicate-of"));
        assert_eq!(round_trip(&appended), appended);

        let deduped = AppendQuestionResult {
            path: "specs/042-widget/spec.md".into(),
            appended: false,
            duplicate_of: Some("Should rate limits be configurable per tenant?".into()),
            section_created: false,
            status_reverted: false,
            previous_status: None,
        };
        let dv: serde_json::Value = serde_json::to_value(&deduped).unwrap();
        assert_eq!(
            dv["duplicate-of"],
            "Should rate limits be configurable per tenant?"
        );
        assert!(!dv.as_object().unwrap().contains_key("previous-status"));
        assert_eq!(round_trip(&deduped), deduped);
    }

    #[test]
    fn diff_cross_spec_round_trip() {
        use super::{DiffCrossSpecArgs, DiffCrossSpecResult, ListsForm};
        let args = DiffCrossSpecArgs {
            feature: "042-widget".into(),
        };
        assert_eq!(round_trip(&args), args);

        let result = DiffCrossSpecResult {
            window_base: "abc123".into(),
            current_head: "def456".into(),
            cross_spec_paths: Some(vec!["specs/007-sibling/spec.md".into()]),
            form: ListsForm::Inline,
            cross_spec_count: 1,
            unreadable_count: 0,
            unreadable: Vec::new(),
            lists_file: None,
            guidance: None,
        };
        let rv: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(rv["cross-spec-paths"][0], "specs/007-sibling/spec.md");
        // Absent on an ordinary window, so no existing consumer sees a new key.
        assert!(rv.get("guidance").is_none());
        assert!(rv.get("unreadable").is_none());
        assert!(rv.get("unreadable-count").is_none());
        assert_eq!(round_trip(&result), result);
    }

    #[test]
    fn inbox_standing_round_trip() {
        let standing = InboxStanding {
            state: InboxState::Outstanding,
            outstanding: 6,
            oldest: Some("2026-05-19".into()),
            path: "specs/inbox.md".into(),
        };
        let sv: serde_json::Value = serde_json::to_value(&standing).unwrap();
        assert_eq!(sv["state"], "outstanding");
        assert_eq!(sv["outstanding"], 6);
        assert_eq!(sv["oldest"], "2026-05-19");
        // An undeterminable age is absent, never a stand-in date.
        let unknown_age = InboxStanding {
            state: InboxState::Outstanding,
            outstanding: 1,
            oldest: None,
            path: "specs/inbox.md".into(),
        };
        let uv: serde_json::Value = serde_json::to_value(&unknown_age).unwrap();
        assert!(uv.as_object().unwrap().get("oldest").is_none());
        assert_eq!(round_trip(&unknown_age), unknown_age);
    }

    #[test]
    fn append_inbox_round_trip() {
        use super::{AppendInboxArgs, AppendInboxResult};
        let args = AppendInboxArgs {
            text: "security: token logged in plaintext — src/auth.rs".into(),
        };
        let value: serde_json::Value = serde_json::to_value(&args).unwrap();
        assert_eq!(
            value["text"],
            "security: token logged in plaintext — src/auth.rs"
        );
        assert_eq!(round_trip(&args), args);

        let result = AppendInboxResult {
            path: "specs/inbox.md".into(),
            created: false,
            item_count: 3,
        };
        let rv: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(rv["item-count"], 3);
        assert_eq!(round_trip(&result), result);
    }

    /// `process-decisions`' result on the wire, in each of its two forms:
    /// inline, every count and list under its kebab-case name and no
    /// `lists-file`; past the read size, the counts and `lists-file` with no
    /// list (066 scenario `process-decisions-results-have-a-bounded-size`).
    #[test]
    fn process_decisions_result_round_trips_in_both_forms() {
        use super::{DecisionOutcome, DecisionRef, ListsForm, ProcessDecisionsResult};
        let decision = DecisionRef {
            covers: None,
            key: "grounding — m".into(),
            outcome: DecisionOutcome::Deferred,
            target: Some("specs/001-x/tasks.md".into()),
            task: None,
            work_item: None,
            reason: None,
            by_rule: false,
        };
        let counts = [
            "matched-count",
            "expired-count",
            "retained-count",
            "lapsed-count",
            "notices-count",
        ];
        let lists = ["matched", "expired", "retained", "lapsed", "notices"];
        let inline = ProcessDecisionsResult {
            matched_count: 1,
            lapsed_count: 1,
            notices_count: 1,
            matched: Some(vec![decision.clone()]),
            expired: Some(Vec::new()),
            retained: Some(Vec::new()),
            lapsed: Some(vec![decision]),
            notices: Some(vec!["n".into()]),
            ..ProcessDecisionsResult::default()
        };
        let v = serde_json::to_value(&inline).unwrap();
        assert_eq!(v["form"], "inline");
        for key in counts.iter().chain(&lists) {
            assert!(v.get(*key).is_some(), "{key}");
        }
        assert!(v.get("lists-file").is_none());
        assert_eq!(round_trip(&inline), inline);

        let file = ProcessDecisionsResult {
            form: ListsForm::File,
            matched_count: 1,
            lists_file: Some(".ductus/results/process-decisions/001-x/a.json".into()),
            ..ProcessDecisionsResult::default()
        };
        let v = serde_json::to_value(&file).unwrap();
        assert_eq!(v["form"], "file");
        assert_eq!(v["matched-count"], 1);
        assert_eq!(
            v["lists-file"],
            ".ductus/results/process-decisions/001-x/a.json"
        );
        for key in lists {
            assert!(v.get(key).is_none(), "{key}");
        }
        assert_eq!(round_trip(&file), file);
    }

    #[test]
    fn check_departures_result_round_trips_in_both_forms() {
        use super::{CheckDeparturesResult, DepartureUnexamined, ListsForm};
        let counts = ["entries-count", "findings-count", "unexamined-count"];
        let lists = ["entries", "findings", "unexamined"];
        let inline = CheckDeparturesResult {
            form: ListsForm::Inline,
            entries: Some(Vec::new()),
            entries_count: 0,
            findings: Some(Vec::new()),
            findings_count: 0,
            unexamined: Some(vec![DepartureUnexamined {
                reason: "rule-not-installed".into(),
                line: 3,
            }]),
            unexamined_count: 1,
            lists_file: None,
        };
        let v = serde_json::to_value(&inline).unwrap();
        assert_eq!(v["form"], "inline");
        for key in counts.iter().chain(&lists) {
            assert!(v.get(*key).is_some(), "{key}");
        }
        assert!(v.get("lists-file").is_none());
        assert_eq!(round_trip(&inline), inline);

        let file = CheckDeparturesResult {
            form: ListsForm::File,
            entries: None,
            entries_count: 2,
            findings: None,
            findings_count: 1,
            unexamined: None,
            unexamined_count: 1,
            lists_file: Some(".ductus/results/check-departures/001-x/a.json".into()),
        };
        let v = serde_json::to_value(&file).unwrap();
        assert_eq!(v["form"], "file");
        assert_eq!(v["entries-count"], 2);
        assert_eq!(
            v["lists-file"],
            ".ductus/results/check-departures/001-x/a.json"
        );
        for key in lists {
            assert!(v.get(key).is_none(), "{key}");
        }
        assert_eq!(round_trip(&file), file);
    }

    /// The spec-058 shapes on the wire: every field name is kebab-case, and
    /// each type round-trips. The commands and the data model name these
    /// fields, so a rename here is a contract change the tests must see.
    #[test]
    fn disposition_shapes_round_trip_with_their_wire_names() {
        use super::{
            AnalysisFinding, AnalysisTier, DecisionOutcome, DecisionRecord, DecisionRef,
            Disposition, DispositionOutcome, Dispositions, ProcessDecisionsArgs, ReviewObservation,
        };
        let counts = Dispositions {
            fixed: 1,
            deferred: 2,
            waived: 3,
            undispositioned: 4,
        };
        let v = serde_json::to_value(counts).unwrap();
        assert_eq!(v["undispositioned"], 4);
        assert_eq!(round_trip(&counts), counts);

        let decision = DecisionRef {
            covers: None,
            key: "grounding — m".into(),
            outcome: DecisionOutcome::Deferred,
            target: Some("specs/001-x/tasks.md".into()),
            task: None,
            work_item: None,
            reason: None,
            by_rule: false,
        };
        let v = serde_json::to_value(&decision).unwrap();
        assert_eq!(v["outcome"], "deferred");
        assert!(v.get("reason").is_none());
        assert_eq!(round_trip(&decision), decision);

        let args = ProcessDecisionsArgs {
            feature: Some("001-x".into()),
            record: DecisionRecord::Analysis,
            fired: vec!["grounding — m".into()],
            fired_violations: Vec::new(),
            restricted: true,
            since: None,
            fired_json: None,
            fired_violations_json: None,
        };
        let v = serde_json::to_value(&args).unwrap();
        assert_eq!(v["record"], "analysis");
        assert_eq!(v["restricted"], true);
        assert_eq!(round_trip(&args), args);

        let finding = AnalysisFinding {
            tier: AnalysisTier::HardFail,
            family: "grounding".into(),
            message: "m".into(),
            path: "spec.md".into(),
            live: false,
            disposition: Disposition {
                outcome: DispositionOutcome::Fixed,
                target: None,
                task: None,
                work_item: None,
                reason: None,
                by_rule: false,
            },
            decision_key: Some("grounding — earlier wording".into()),
        };
        let v = serde_json::to_value(&finding).unwrap();
        assert_eq!(v["tier"], "hard-fail");
        assert_eq!(v["live"], false);
        assert_eq!(v["decision-key"], "grounding — earlier wording");
        assert_eq!(v["disposition"]["outcome"], "fixed");
        assert_eq!(round_trip(&finding), finding);

        let observation = ReviewObservation {
            text: "perf: slow".into(),
            path: "a.rs".into(),
            disposition: Disposition {
                outcome: DispositionOutcome::Waived,
                target: None,
                task: None,
                work_item: None,
                reason: Some("noise".into()),
                by_rule: false,
            },
            decision_key: Some("perf: slow — `a.rs`".into()),
            contract_break: false,
            real_bug: false,
        };
        let v = serde_json::to_value(&observation).unwrap();
        assert_eq!(v["decision-key"], "perf: slow — `a.rs`");
        assert_eq!(v["disposition"]["outcome"], "waived");
        assert!(v["disposition"].get("by-rule").is_none(), "{v}");
        assert!(v.get("contract-break").is_none(), "{v}");
        assert_eq!(round_trip(&observation), observation);

        let ruled = ReviewObservation {
            contract_break: true,
            disposition: Disposition {
                by_rule: true,
                ..observation.disposition.clone()
            },
            ..observation
        };
        let v = serde_json::to_value(&ruled).unwrap();
        assert_eq!(v["disposition"]["by-rule"], true);
        assert_eq!(v["contract-break"], true);
        assert_eq!(round_trip(&ruled), ruled);
    }

    /// Spec 079, AC34: `real-bug` is absent when false and round-trips when true.
    #[test]
    fn a_real_bug_observation_round_trips_with_its_wire_name() {
        use super::ReviewObservation;
        let plain = ReviewObservation {
            text: "bug: drops a row".into(),
            path: "a.rs".into(),
            ..ReviewObservation::default()
        };
        let v = serde_json::to_value(&plain).unwrap();
        assert!(v.get("real-bug").is_none(), "{v}");
        let real = ReviewObservation {
            real_bug: true,
            ..plain
        };
        let v = serde_json::to_value(&real).unwrap();
        assert_eq!(v["real-bug"], true);
        assert_eq!(round_trip(&real), real);
    }

    #[test]
    fn check_artifacts_round_trip() {
        use super::{
            ArtifactFinding, CheckArtifactsArgs, CheckArtifactsResult, ListsForm, SkippedTarget,
        };
        let args = CheckArtifactsArgs {
            feature: "022-deterministic-runtime".into(),
        };
        assert_eq!(round_trip(&args), args);

        let result = CheckArtifactsResult {
            feature: "022-deterministic-runtime".into(),
            status: "planned".into(),
            findings: Some(vec![ArtifactFinding {
                family: "artifact-completeness".into(),
                severity: crate::schema::severity::AnalyzeSeverity::Blocking,
                message: "plan.md is required at status 'planned' but does not exist".into(),
                path: "specs/022-deterministic-runtime/plan.md".into(),
            }]),
            findings_count: 1,
            clean: false,
            skipped: Some(vec![SkippedTarget {
                family: "link-adjacent-drift".into(),
                reason: "target-missing".into(),
                path: "specs/022-deterministic-runtime/scenarios/renamed.md".into(),
            }]),
            skipped_count: 1,
            path: "specs/022-deterministic-runtime/spec.md".into(),
            form: ListsForm::Inline,
            lists_file: None,
        };
        let rv: serde_json::Value = serde_json::to_value(&result).unwrap();
        assert_eq!(rv["findings"][0]["family"], "artifact-completeness");
        assert_eq!(rv["findings"][0]["severity"], "blocking");
        assert_eq!(rv["clean"], false);
        assert_eq!(round_trip(&result), result);
    }
}

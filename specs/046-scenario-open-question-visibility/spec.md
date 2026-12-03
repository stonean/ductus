---
status: done
dependencies: [009-scenario-targeting, 022-deterministic-runtime, 080-deterministic-runtime-efficiency]
next-criterion: 34
---

# 046 — Scenario open-question visibility

Make a scenario's unresolved open questions count toward its parent spec's completion state and remaining work, without merging them into the spec body's own question set.

A scenario exists to organize information — to keep `spec.md` from becoming one huge document. Its questions are still the spec's questions for the purpose of "is this feature done, and what is left?", even though they are authored, displayed, and resolved separately.

> **Signpost:** [067 — Analyze and Audit Checks](../067-analyze-and-audit-checks/spec.md) extended the placeholder guard of AC18: the parser skips a list item that says none (`- None`, `- N/A`, `- None — …`) in the same places, so `check-artifacts` does not block a clarified spec over one. A question that merely begins with the word still counts.
>
> **Signpost:** [084 — Reopen for owed code, review every code change](../084-reopen-for-owed-code-review-every-code-change/spec.md) stopped `/{project}:analyze --fix` setting a `done` spec back to `in-progress` for a scenario's unresolved open question. The question stays a blocking finding at `done` with its two exits and still holds a spec short of `done` at the gate, and the spec reopens only when its answer adds a task or a criterion. AC23 and AC30 state it.

## Motivation

**Before this feature**, every signal that answered *"does this spec have unresolved questions?"* read the spec body only, so scenario-scoped questions were invisible wherever it mattered:

- `read-spec` derived its open-question count from the spec body, with nothing unioned in from `scenarios/*.md` (`runtime/src/primitives/read_spec.rs`'s `open_questions` derivation in `run`).
- `/{project}:target` read a scenario file only when a scenario was explicitly targeted, so a feature-level target never saw them (`framework/commands/target.md`, step 6).
- `/{project}:status` loaded scenario detail only for the session-targeted scenario; per-spec rows carried a scenario *count* and nothing about their questions (`runtime/src/primitives/dashboard.rs`, `load_scenario_detail`).
- `check-artifacts` had no family for them, so `/{project}:analyze` stayed silent: its four families, `artifact-completeness`, `task-consistency`, `scenario-consistency` and `review-state-drift` (`runtime/src/primitives/check_artifacts.rs` at `4df36568^`), covered no scenario question.

The consequence was that a spec whose scenario carried blocking design questions reported zero open questions, and the Status → next action table routed it to `/{project}:implement` (`framework/commands/target.md` at `8c4ead71^`).

The past tense is deliberate: this section describes the state that motivated the work, and three of those four bullets are no longer true precisely because this spec shipped. Only the first still holds, and by design — the spec-body count stays spec-body-only.

### Observed case

An adopter repo running a backend service, spec `033-shared-request-primitives`, scenario
`query-filter-type-conformance`: three open questions, one deciding a wire contract. `read-spec` reported no open questions, `check-artifacts` returned a single unrelated finding, and the pipeline pointed at `/implement`, as the owner reported it from that project; its tree is out of reach here, so the run is not re-derivable from this repository. Implementing then would have meant building against three unmade decisions.

### What already works

Two capabilities existed before this spec and were **not** part of this gap:

- `/{project}:clarify` has a scenario-targeted branch that resolves scenario open questions in place (`framework/commands/clarify.md` step 1, and §Scenario-targeted clarify in `framework/reference/clarify.md`).
- `/{project}:target` and `/{project}:status` route to `clarify (scenario-targeted)` when a scenario is targeted and carries questions (`framework/commands/target.md` §Status → next action; `next_action` in `runtime/src/primitives/pipeline_view.rs`).

The gap was **discovery and completion-gating at feature level**, not resolution, which AC33 later shared as well. A contributor who already knew which scenario to target was served; one who targeted the feature was not.

## Design decision: separate counts, shared resolution and completion

Resolution is shared, changed 2026-11-30 (AC33). A feature-targeted `/{project}:clarify` resolves the spec body's questions and then each scenario's, one at a time, writing each answer to the file that holds the question; the scenario-targeted branch still resolves one scenario's alone. This spec first held resolution independent, a feature-targeted run walking the body only, which sent a contributor who had targeted the feature to retarget each scenario to answer the questions that run had just listed (the owner's report from an adopting project, 2026-11-30).

Discovery is not independent — corrected 2026-08-16. This spec originally also held that feature-targeted clarify *does not surface* scenario questions and is "unchanged". That was wrong, and [022's `scenario-open-question-signal`](../022-deterministic-runtime/scenarios/scenario-open-question-signal.md) revises it: clarify is a discovery surface — it is where a contributor goes to ask what is unresolved — and it already held the answer and discarded it. Its gate step invokes `read-spec`, whose result carries `scenario-open-questions` alongside the count it branches on (`framework/commands/clarify.md` step 2). The consequence was a spec with zero body questions and a non-empty scenario list stopping at *"Run `/{project}:implement` to continue implementation"*, the Gate table's `already {status}` row in that file — an affirmative next step over exactly the questions the `done` gate blocks on, from a framework that ships `QUAL-CLAIM-001`. Feature-targeted clarify now **reports** those questions, naming every carrying scenario and the scenario-targeted command that resolves them. Since AC33 it resolves them as well; it gates nothing.

Completion is shared. Because a scenario is an organizational split of the spec rather than a separate artifact class, its unresolved questions block the parent spec's `done`.

This rules out unioning scenario questions into the spec body's open-question count — for a reason that survives the correction above. Merging would make a spec's status contradict its own body: the body's count is what `clarified` asserts and what the `draft → clarified` edge turns on, while scenario questions are remaining work that gates `done`. The two answer different questions, so the signal is **separate and additive**, not merged. (The original rationale — that feature-targeted clarify "would arrive with nothing to act on" — was true of a *merged* count and false of a *separate* field; only the reason changed, not the conclusion.)

## Behavior

### A distinct scenario-question signal

The spec-reading surface reports scenario open questions as their own field, distinct from the spec body's open-question count, with each entry tagged by its source scenario file. The spec body count keeps its current meaning and its current effect on routing.

### Completion gating

A spec does not reach `done` while any scenario under it has unresolved open questions. This joins the existing `/{project}:review` gate on the `in-progress → done` transition rather than replacing
it: both must pass. §spec-lifecycle's definition of `done` and §readiness-check's "All open questions are resolved" state explicitly that scenario questions are included.

### What counts as an open question

The gate rests on an existing definition rather than a new one. §spec-requirements states that open questions must be resolved before the plan phase, and §spec-lifecycle makes `draft` the status that tolerates them: an **open question is an undecided blocker**. A question that would survive into `done` was never one.

A question deferred pending a condition — "not now; revisit when X lands" — is therefore **resolved, with a condition**, and belongs in the scenario's `## Resolved Questions`, whose template (`framework/templates/spec/scenario.md`) describes it as holding answers preserved for context. Deciding not to decide yet, and recording what will settle it, is an answer. The question stays next to the behavior it concerns; only its section changes.

This is deliberately a **convention, not machinery**. A `## Deferred Questions` section that the gate skipped, or a skip marker, would be a sanctioned hiding place: anything blocking could be relabelled to ship past the gate, which is the failure this spec exists to prevent, reintroduced under an approved name. The trade-off is accepted with its cost stated — classification is the author's judgment and nothing mechanical verifies it. A convention that can be misapplied is safer than a mechanism that legitimises the misapplication.

Both exits are surfaced wherever the gate or the finding fires: resolve the question, or record it as deferred with its trigger.

### Remaining work surfaces

`/{project}:target` and `/{project}:status` report outstanding scenario questions for a feature even when no scenario is targeted, and name the scenarios carrying them so the contributor can target one.
The recommended next action for such a feature is scenario-targeted clarification, not implementation.

### Analyze coverage

`/{project}:analyze` reports a finding for a spec with unresolved scenario questions, in the shape of the existing scenario-consistency family. The finding is blocking on a `done` spec — that state contradicts the completion rule above — and advisory otherwise.

This extends surfaces introduced by [022-deterministic-runtime](../022-deterministic-runtime/spec.md) and builds on scenario targeting from [009-scenario-targeting](../009-scenario-targeting/spec.md).

## Implementation ownership

This spec owns the requirement — what the signal means, that it gates `done`, and how it surfaces. It does not own the primitives that carry it.

The primitive-level changes land as **scenarios under 022-deterministic-runtime**, which owns the deterministic runtime and the command steps that invoke it:

- the distinct scenario-open-question field on the spec reader;
- the third pre-done gate check, ordered after markdown lint and before the `review:` block;
- the `scenario-open-questions` finding family;
- the dashboard's Scenarios-column suffix, Next Action override, and callout;
- both parser fixes — comment- and fence-awareness, and the widened placeholder guard.

Each of those scenarios back-links here per §cross-spec-impact. Recording them on a `done` 022 reopens it through the task each scenario appends — the reopen this spec's first resolved question affirms.

What stays with this spec: the constitution amendments to §spec-lifecycle's `done` definition and §readiness-check, and the acceptance criteria below. Those criteria are verified against shipped behavior regardless of which spec's tasks produced it, so this spec cannot reach `done` before the 022 scenarios do.

## Edge Cases

- **No `scenarios/` directory, or scenarios with no `## Open Questions` section** — zero outstanding questions. No signal, no gate block, no finding, no change to any readout.
- **A scenario whose Open Questions section holds only a placeholder** — zero, per the placeholder rule above.
- **An unreadable or malformed scenario file** — contributes no questions, so it never blocks the `done` gate (AC22): nothing can be proven about a file that cannot be parsed, and the gate does not fail closed on its own inability to read. It is still surfaced, never dropped (AC32): `read-spec` names it in `scenario-files-unreadable`, `/{project}:analyze` records it as an unexamined target below `done`, and on a `done` spec `check-artifacts` reports it as a blocking finding (AC22). A malformed file's markdown is lint's to report, and lint runs ahead of the scenario check in the same gate.
- **Non-`.md` files, and case-varying filenames, under `scenarios/`** — the shared scenario-file listing (`list_scenario_files` in `runtime/src/primitives/mod.rs`) defines the set, so this feature inherits its behavior rather than defining a second rule.
- **Many scenarios carrying questions** — all are listed, with no cap and no truncation: past the read size a primitive's result moves the list whole to the file its `lists-file` names, the bound [080](../080-deterministic-runtime-efficiency/spec.md) gives every result that grows with the corpus (`BE-PAYLOAD-001`). Only the pipeline view cuts: past the read size it counts the question lines it does not show and, on the model path, names the file holding them all. A bounded readout that silently dropped scenarios would read as "these are the ones that need attention" while hiding others; the view's count says what it left out, and its file holds it.
- **A question resolved between the gate check and the status write** — the gate re-reads the scenarios at check time (`scenario_question_block` in `runtime/src/primitives/check_review_gate.rs`), and `set-status` guards the `from` status and its own read of `spec.md`, never the scenarios (`ductus set-status --help`). A resolution landing inside that window is accepted: it can only turn a block into a pass, and the next gate run agrees.
- **A `done` spec that already carries unresolved scenario questions when this feature ships** — reported as a blocking finding, with no grandfather exemption (`--fix` does not revert it, since a scenario's question reopens nothing). Unlike an absent `review:` block, which genuinely marks a spec as predating its feature, unresolved scenario questions are a real present-tense defect regardless of when they arrived. Exempting them would preserve exactly the state this spec exists to prevent.

## Acceptance Criteria

- [x] AC1: Scenario open questions are reported as a field distinct from the spec body's open-question count, with each entry tagged by its source scenario file
- [x] AC2: The spec body's open-question count is unchanged in meaning and value by this feature
- [x] AC32: A scenario file that cannot be read is reported rather than silently dropped — it contributes no questions and does not block the pre-`done` gate, but the reading surface names it and `/{project}:analyze` records it as an unexamined target, so an empty scenario-question result distinguishes "every scenario examined, none carries a question" from "a scenario could not be examined"
- [x] AC31: Feature-targeted `/{project}:clarify` reports outstanding scenario open questions in every gate branch where the field is non-empty — including the `already {status}` and `done` branches, which modify no file but the scenarios whose questions they resolve (AC33) — naming every carrying scenario and the scenario-targeted command that resolves them, and is suppressed entirely rather than rendered as "0 outstanding" when the field is empty
- [x] AC4: A spec with one or more unresolved scenario open questions cannot be advanced to `done`
- [x] AC5: The `done` block is reported with the blocking scenario named, not as a generic gate failure
- [x] AC6: A spec whose scenarios have no unresolved questions advances to `done` exactly as it does today
- [x] AC7: §spec-lifecycle's `done` definition and §readiness-check state that scenario open questions are included
- [x] AC8: `/{project}:target` on a feature with unresolved scenario questions reports their count and the scenarios carrying them, without a scenario being targeted
- [x] AC9: When several scenarios carry questions, `/{project}:target` lists all of them in case-insensitive filename order and recommends no specific one
- [x] AC10: `/{project}:target` on such a feature recommends scenario-targeted clarification rather than `/{project}:implement`
- [x] AC11: `/{project}:status` shows the outstanding scenario-question count as a suffix on the existing Scenarios column, and leaves the cell unchanged when the count is zero
- [x] AC12: `/{project}:status` overrides the Next Action cell to `clarify (scenario)` for a spec with outstanding scenario questions, and renders a callout below the table naming the specs and the scenarios carrying them
- [x] AC13: A spec in recovery state with outstanding scenario questions renders `clarify (recovery)` in the Next Action cell and both callouts
- [x] AC14: `/{project}:analyze` reports a finding for a spec with unresolved scenario questions — blocking at `done`, advisory otherwise
- [x] AC15: A feature with no `scenarios/` directory, or with scenarios carrying no Open Questions section, produces no finding and no behavior change
- [x] AC16: Scenario open questions are parsed by the same parser the spec body uses, with `## Resolved Questions` entries excluded
- [x] AC17: Questions inside HTML comments or fenced code blocks are not counted, in a scenario or in a spec body — a spec scaffolded from the shipped template reports zero open questions, not the template's commented-out examples
- [x] AC18: Both the spec placeholder (`*None — all resolved.*`) and the scenario placeholder (`*None — captured during scenario authoring.*`) are skipped, including when authored as a list bullet
- [x] AC19: Recording a scenario that carries open questions on a `done` spec reopens it to `in-progress` through the unchecked task the scenario appends, not through the question back-edge to `draft`; the spec body's `## Open Questions` section is not written to, and a scenario's open question alone reopens nothing
- [x] AC20: The pre-done review gate evaluates scenario open questions as a third check, ordered after markdown lint and before the `review:` block, and the first failing check still wins
- [x] AC21: The gate's blocked message names the scenarios carrying unresolved questions
- [x] AC22: An unreadable or malformed scenario file never blocks the `done` gate: `check-review-gate` yields no block for an unreadable scenario, and the fail-open posture is deliberate (a gate that failed closed on its own inability to read is one people route around). `check-artifacts` emits a **blocking** finding when a `done` spec's own artifact cannot be read, with `scenario-open-questions` named as the motivating family — an unreadable scenario contributes no questions and, as a skip, no finding, so a scenario carrying unresolved questions that would not parse would pass the gate this spec built to catch exactly that
- [x] AC23: A `done` spec carrying unresolved scenario questions when this feature ships is reported, blocking at `done`, with no grandfather exemption; `/{project}:analyze --fix` does not revert it, and the question still holds it short of `done` at the gate
- [x] AC24: All scenarios carrying questions are listed with no cap or truncation, except by the pipeline view past the read size, which counts the question lines it does not show and, on the model path, names the file holding them all
- [x] AC25: The gate's guidance and the analyze finding's suggested fix both offer two exits — resolve the question, or record it in `## Resolved Questions` as deferred with its trigger condition
- [x] AC26: A question recorded under `## Resolved Questions` never blocks `done`, whether or not it names a deferral condition
- [x] AC27: No section or marker exists that exempts a question from the gate while it remains under `## Open Questions`
- [x] AC28: The primitive-level changes land as scenarios under `022-deterministic-runtime`, each back-linking to this spec, with 022's data-model updated for the new field; the finding family and the gate's block are recorded in the data-models of `067-analyze-and-audit-checks` and `066-audit-records-and-the-completion-gate`, where `d852b627` moved them from 022's
- [x] AC29: The constitution amendments to §spec-lifecycle and §readiness-check land with this spec, not with 022
- [x] AC30: `/{project}:analyze --fix` does not revert a `done` spec for a scenario's unresolved open question: the finding is blocking at `done` and the gate still blocks, but the question reopens nothing and the spec is reopened only by the task or criterion its answer adds (spec 084)
- [x] AC33: Feature-targeted `/{project}:clarify` resolves the feature's scenario open questions in the same run, in every gate branch, the `already {status}` and `done` branches included: after the spec body's questions, or when the body holds none, it walks each scenario carrying one, in `read-spec`'s scenario order and one question at a time, and moves each resolution to that scenario's `## Resolved Questions`. Scenario questions never join the body's open-question count, so the gate's branches and the `draft → clarified` edge still turn on the body's questions alone

## Open Questions

*None — all resolved.*

## Resolved Questions

**Does adding a scenario that carries open questions take the question back-edge (`clarified | planned | in-progress → draft`) rather than the scenario back-edge (`done → in-progress`)?**

No. A question-carrying scenario reopens a `done` spec to `in-progress` exactly as any other scenario does, through the unchecked task it appends, and a scenario's open question alone reopens nothing.

The question back-edge exists because, per §spec-lifecycle, `draft` is the only status that tolerates open questions — but that reasoning is about **spec-body** questions. Scenario questions are counted apart from the body's under this spec's design decision, and the spec body's count is unchanged in meaning and value. Taking the question edge would therefore park the spec at `draft` (the "has unresolved questions" state) while its `## Open Questions` section is empty — a status contradicting its own artifact.

The routing pressure comes from the scenario-question signal and the `done` gate instead. `in-progress` with an outstanding scenario-question signal is both true and actionable: it routes to scenario-targeted `/{project}:clarify`, which can resolve them. This also keeps the back-edge rule unconditional — one trigger, one edge, no branch on scenario content.

**Where does the `done` gate live — `/{project}:implement`'s completion step, the review gate alongside `review.blocking`, or a `check-artifacts` finding that `/{project}:analyze --fix` reverts?**

Both the review gate and the analyze finding, mirroring how review-state drift already works. These are not competing options: §spec-lifecycle states that the review gate composes with `/{project}:analyze`, which flags drifted `done` specs, and with the shipped CI template, and §design-principles bars a pipeline feature that depends on human diligence.

- **Prevention** — the pre-done review gate gains scenario open questions as a third check. It is structurally identical to the two already there: a deterministic pre-done condition returning a canonical `blocked: …` message as a domain outcome, evaluated before the completion confirmation and the status write.
- **Detection** — the `check-artifacts` scenario-open-questions family catches a spec that reached `done` anyway (a bypassed gate, a hand-edited frontmatter, a spec predating this feature), and reports it as a blocking finding, which `--fix` does not revert, since a scenario's open question reopens nothing (spec 084).

Check order within the gate is markdown lint → scenario open questions → review block, first failing check wins. An unresolved design question is more upstream than a missing review, so surfacing it first avoids sending a contributor to run `/{project}:review` against a design that is about to change.

Describing the check in `/{project}:implement`'s completion step remains correct for the markdown-only path, but prose alone is not the home — that would leave the check unmechanized on the runtime path.

**How does `/{project}:status` render outstanding scenario questions in a glance-sized table row?**

By mirroring the recovery-state treatment, which does both of the things this question framed as alternatives — a Next Action override in the row plus a callout line below the table (`next_action` and the `Recovery:` callout in `runtime/src/primitives/pipeline_view.rs`). No new column is added.

- **Scenarios column** — the existing count gains a suffix when the spec has outstanding scenario questions (`3` → `3 (2 open)`), and is unchanged when it has none. Reusing the column keeps the glance table from growing.
- **Next Action** — overrides to `clarify (scenario)`, the same shape as the existing `clarify (recovery)` override.
- **Callout below the table** — names the specs and the scenarios carrying questions. A table cell cannot hold scenario slugs, so this is where the naming requirement is met for `/{project}:status`; `/{project}:target` renders a single feature and names them inline instead.

**Precedence.** When a spec is in recovery state (spec-body questions at `clarified` or later) *and* has outstanding scenario questions, recovery wins the Next Action cell — it is the more upstream defect and reverts the spec to `draft`, after which the scenario questions remain to be resolved. Both callouts render; only the cell is exclusive.

**When several scenarios carry questions, does `/{project}:target` recommend a specific one, or list them all?**

List them all; do not single one out. The recommended *action* stays singular and unambiguous — scenario-targeted `/{project}:clarify` — but which scenario to target is the contributor's choice.

Nothing mechanical can rank them. Question count is not importance: one wire-contract decision outweighs three cosmetic ones, and no deterministic signal distinguishes them. An ordering presented as a recommendation would be arbitrary authority manufactured from a signal that does not exist, which §grounding cuts against. There is also a direct precedent — `/{project}:target` given an unmatched scenario slug already lists the available scenarios and asks the user to choose (its step 7).

Ordering is the existing case-insensitive filename order used by the shared scenario-file listing — the same set and order `check-artifacts` derives scenario slugs from and the dashboard counts (`list_scenario_files` and `scenario_name_cmp` in `runtime/src/primitives/mod.rs`). Reusing it keeps the readout deterministic and avoids introducing a second ordering rule.

**Is the scenario question parser the same one that reads the spec body's `## Open Questions`?**

Yes — the same parser, applied to the scenario body with the same section heading: `parse_open_questions` in `runtime/src/primitives/read_spec.rs`, which takes the heading, folds wrapped continuation lines, and is shared with `runtime/src/primitives/append_question.rs` so that dedup and reads agree on the entry set. `## Resolved Questions` needs no special handling: the section walker scopes to a single heading (`section_line_indices` in `runtime/src/primitives/mod.rs`), so resolved entries are excluded structurally. plan.md's *The parser fix is a prerequisite, not a parallel task* cites the code behind each fact here and in the two defects below.

Reuse was conditional on two defects being fixed as part of this feature, both found by inspecting the behavior at the time (`runtime/src/primitives/read_spec.rs` at `8c4ead71^`):

1. **The questions parser was not comment-aware.** It used the plain section walker (`section_lines`), while the acceptance-criteria parser used the comment- and fence-aware variant (`section_line_indices`). Scaffolding a spec from the shipped template and reading it back returned the template's three *commented-out* example questions as real open questions, while acceptance criteria correctly came back empty (the measurement plan.md's *The parser fix is a prerequisite, not a parallel task* records). That was largely latent, because `/{project}:specify` overwrites the comment block moments later. Under this spec it would have stopped being latent: a commented-out bullet in a scenario's Open Questions would have become an unresolved question blocking the parent spec from `done`, turning a cosmetic miscount into a hard gate failure. The parser moved to the comment- and fence-aware walker (`8c4ead71`), which also fixed the phantom-question count for spec bodies.

2. **The placeholder guard was spec-specific.** It skipped an exact match on `*None — all resolved.*`, but `create-scenario` emits `*None — captured during scenario authoring.*` (`runtime/src/primitives/create_scenario.rs`). Neither is a list bullet, so both were ignored — the safety was incidental rather than intended. The guard became a small set covering both placeholder strings (`is_placeholder_question` in `runtime/src/primitives/read_spec.rs`), so the behavior does not depend on nobody authoring a placeholder as a bullet.

Both were pre-existing defects that this feature raised the severity of rather than introduced; they were folded in here rather than tracked separately, because the `done` gate was not safe to ship without them.

**Does this interact with the link-target state read specified in spec `045-decision-state-drift-detection`?**

Yes, in one direction only: this spec owns the scenario open-question capability and 045 consumes it. The dependency is declared in 045's frontmatter and absent from this spec's (`specs/045-decision-state-drift-detection/spec.md`'s `dependencies:` lists 046), keeping the generated graph acyclic — which is also why 045 is referenced here by slug rather than by inline link.

What 045 needs is exactly what the parser decision above specifies: a scenario's open-question count, read through the shared comment-aware parser. It reads that count; it does not reinterpret it. 045's own question about how a link targeting a scenario behaves — a scenario has no `status` field (§scenarios), so the question count is the only target state available — belongs to 045 and constrains nothing here.

One invariant is worth stating so it is not rediscovered later: the count 045 reads MUST be the same count that gates `done`. A second, independent scenario-question reader in 045 could flag a link as contradicting a state the gate disagreed with. The shared parser named above is the single source, which the parser criterion already requires.

This question adds no work to this spec; it records the relationship.

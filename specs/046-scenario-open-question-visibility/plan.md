# 046 — Scenario open-question visibility Plan

Implements [046 — Scenario open-question visibility](spec.md).

## Overview

Scenario open questions become a first-class signal that is **separate from** the spec body's count, gates `done`, and surfaces as remaining work. Feature-targeted `/{project}:clarify` resolves them after the spec body's questions (AC33), while the count each gate branch turns on stays the body's.

Per the spec's Implementation ownership section, the work splits across two specs. This plan sequences both, but only the constitution amendments and this spec's own artifacts are authored here; the primitive and command-doc changes are authored as scenarios under [022 — Deterministic Runtime](../022-deterministic-runtime/spec.md), each back-linking to this spec.

The critical path is the parser fix. Everything else reads the count the parser produces, so it lands first and alone.

## Technical Decisions

### The parser fix is a prerequisite, not a parallel task

`parse_open_questions` (`runtime/src/primitives/read_spec.rs`) walks `section_line_indices`, which is comment- and fence-aware, as the acceptance-criteria parser (`parse_checkboxes` in `read_spec.rs`) does. Before the fix it walked `section_lines`, which is not (`read_spec.rs` at `8c4ead71^`), as a scaffold showed against that tree: a spec from `framework/templates/spec/spec.md` read back through `read-spec` returned `[]` for `acceptance-criteria` and the template's three commented-out examples for `open-questions`.

Under this feature a phantom question blocks `done`, so the fix landed before any consumer read the count, as task 1 (`8c4ead71`).

The placeholder guard (`is_placeholder_question` in `read_spec.rs`, which `push_question` calls) widened in the same change: it had exact-matched `*None — all resolved.*`, while `create_scenario.rs` emits `*None — captured during scenario authoring.*`. Both are members of its skip set.

**Blast radius.** `parse_open_questions` is `pub(crate)` and shared with `append-question`'s dedup (`runtime/src/primitives/append_question.rs`), so the fix changed both readers at once — which is the point: they must agree. A spec whose Open Questions section holds no commented-out or fenced bullet reports the same count, by construction: the change drops only those bullets.

### Scenario questions are a sibling field, never merged

`read-spec`'s result gains a field parallel to `open-questions`, each entry carrying its source scenario. `open-questions` itself is untouched — the spec-body count keeps its current meaning, its current value, and its current routing effect. That is what keeps feature-targeted `/{project}:clarify`'s **branching** unchanged: it still branches on the field it always read. It now also *reports* the sibling field (corrected 2026-08-16 — see the spec's design-decision section and [022's `scenario-open-question-signal`](../022-deterministic-runtime/scenarios/scenario-open-question-signal.md)), and since AC33 resolves it, neither of which changes a branch (§Feature-targeted clarify resolves scenario questions below).

Rejected: unioning into `open-questions`. Merging would make a spec's status contradict its own body — the body's count is what `clarified` asserts and what the `draft → clarified` edge turns on, while scenario questions are remaining work that gates `done`. The two answer different questions, so the field stays separate and additive.

### The gate extends `check-review-gate` rather than adding a primitive

`check-review-gate` (`runtime/src/primitives/check_review_gate.rs`) already owns the pre-done gate: ordered checks, first failure wins, canonical `blocked:` message, every verdict a domain outcome rather than an error. The scenario check becomes a third `blocked-by` variant between `markdown-lint` and the `review:` block, per the spec's ordering decision.

It adds a value to `blocked-by`, a response enum the schema does not document as open (`ReviewGateBlock` in `runtime/src/schema/primitives.rs`), so `BE-COMPAT-001` classes it breaking for a consumer matching `blocked-by` against a closed set. The runtime is within major version zero (pre-1.0, by `runtime/Cargo.toml`'s `version`), so a breaking change ships in a minor bump: this one shipped in `ductus-v0.28.0`, the bump `runtime/CHANGELOG.md`'s 0.27.0 entry gives a gate's new blocking outcome, though those notes did not record it. No new primitive, and no new call site in `/{project}:implement` (step 11 invokes it, `framework/commands/implement.md`).

### Detection mirrors review-state drift exactly

`check-artifacts` gains a `scenario-open-questions` family alongside its existing four (`check_artifacts.rs`'s `artifact-completeness`, `task-consistency`, `scenario-consistency` and `review-state-drift` families). It is blocking on a `done` spec and advisory otherwise, and `--fix` does not revert the spec for it (spec 084, `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`; it reverted `done → in-progress` through `set-status` before): a scenario's open question reopens nothing and still holds the spec short of `done` at the gate.

No grandfather clause, unlike review-state drift. An absent `review:` block genuinely marks a spec as predating its feature; an unresolved scenario question is a present-tense defect whenever it arrived.

### Rendering reuses the recovery-state shapes

The pipeline view carries the two shapes needed: a Next Action override and a callout naming specs (`next_action` and the `Recovery:` callout in `runtime/src/primitives/pipeline_view.rs`). The Scenarios column gains a suffix rather than the table gaining a column, so the glance stays glanceable. Recovery state wins the Next Action cell when both apply; both callouts render.

### Feature-targeted clarify resolves scenario questions

AC33 replaced the former AC3, which held resolution to the scenario-targeted branch (the owner's report from an adopting project, 2026-11-30): a feature-targeted `/{project}:clarify` walks each scenario's open questions after the spec body's, or when the body holds none, in `read-spec`'s scenario order and one at a time, writing each answer to that scenario's `## Resolved Questions`.

- **Every gate branch walks them** but a declined recovery, which exits at step 3 before the walk, the `already {status}` and `done` branches included, which then modify no file but those scenarios; AC31's no-write clause says so (corrected at the operator's decision, 2026-11-30). The count each branch turns on stays the body's, so the `draft → clarified` edge and the branches are unchanged; the report names what is left open wherever the run ends, at step 13 or at the stop of a branch, a declined recovery, a failed validation gate or a denied transition (`framework/commands/clarify.md` step 2, `framework/reference/clarify.md` §Scenario open-question report).
- **Under `ductus exec` the walker writes no answer**, for a body question or a scenario's, since applying each answer is host work (`clarify.md` step 6). Step 6's fan-out asks `open-questions` and then `scenario-open-questions` (`Walker::clarify_questions` in `runtime/src/interpreter/mod.rs`), and a scenario question's request carries `question.scenario-path`, the file its answer goes to (`scenario_file` in `runtime/src/interpreter/payload.rs`), so the host writes it there. The path names the `file` each `read-spec` entry carries (`ScenarioOpenQuestion.file`), the name the shared scenario listing gave it, never one rebuilt from the slug, since the listing also takes an `.MD` extension or a leading dot. A scenario-targeted walk asks the body's list alone, as before (`Walker::clarify_questions`); that it should ask its own scenario's, as `clarify.md` steps 1, 6 and 14 say, is deferred to `specs/022-deterministic-runtime/tasks.md`. The exec walk reaches step 6 on every status, since every branch walks the scenarios' questions; the step-3 `set-status` that halts it there first is a defect of 022's exec walker (`Walker::handle_primitive` binds a `set-status` transition for `/implement` alone), deferred to the same file.
- **No `cross-spec-impact:` entry**: the exec walker is 022's surface, and 022's scenarios already link here (`specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md` among them), so an entry would read discharged at once and hold nothing; correcting that scenario records the change in 022 instead, and 009's spec (§Resolved Questions) and plan say the same.
- **Cost.** One `askClarifyQuestion` round trip per scenario question, the same per question as a body question's; no primitive call is added, since step 2's `read-spec` already returns the field.

**`BE-COMPAT-001`**, within major version zero: breaking for an exec host that expects one `askClarifyQuestion` request per spec-body question, since a feature-targeted walk now sends one per scenario question too. Additive: `question.scenario-path`, and `read-spec`'s `scenario-open-questions[].file`. The runtime is pre-1.0 (`runtime/Cargo.toml`'s `version`), so it ships in the next minor bump, recorded under `runtime/CHANGELOG.md`'s `[Unreleased]`.

### No `data-model.md` for this feature

The schema changes are primitive request/response shapes, whose canonical source is [022's data-model](../022-deterministic-runtime/data-model.md) — the `read-spec`, `check-review-gate`, `check-artifacts` and `dashboard` sections. Restating them here would create a second source for one fact, which §drift-prevention forbids. The 022 scenarios update those sections in place.

### Constitution amendments stay with this spec

`§spec-lifecycle`'s `done` row (`framework/constitution.md`) and `§readiness-check`'s "All open questions are resolved" count scenario questions too, an amendment this spec made (`2a67fb34`) where both had read as spec-body-only. It landed here, not in 022 — 022 owns the runtime, not the lifecycle definition.

## Affected Files

Authored under this spec:

| File | Action | Purpose |
| --- | --- | --- |
| `framework/constitution.md` | Modify | §spec-lifecycle `done` row and §readiness-check include scenario questions |
| `specs/046-scenario-open-question-visibility/tasks.md` | Modify | Track this feature's work |
| `framework/commands/clarify.md` | Modify | Feature-targeted run walks scenario questions after the body's |
| `framework/reference/clarify.md` | Modify | The walk and the report of what it leaves open |
| `runtime/src/interpreter/mod.rs` | Modify | Step 6's fan-out covers scenario questions |
| `runtime/src/interpreter/payload.rs` | Modify | A scenario question's request names its file |
| `runtime/src/schema/extensions.rs` | Modify | `ClarifyQuestion.scenario-path` |
| `runtime/src/schema/primitives.rs` | Modify | `ScenarioOpenQuestion.file`, the listed name a scenario question's path is built from |
| `runtime/src/primitives/read_spec.rs` | Modify | Each scenario question carries its listed file name, and each unreadable entry its path |
| `runtime/src/primitives/check_artifacts.rs` | Modify | An unreadable scenario is recorded at the path the scan read |
| `scripts/mutation/unreadable-scenario-paths-046.py` | Create | Mutations proving the recorded path |
| `scripts/mutation/review-022-fixes-2026-11-19.py` | Modify | Its M1 re-anchored on the scan's new line |
| `runtime/src/primitives/check_review_gate.rs` | Modify | Its doc comment names both clarify routes |
| `runtime/CHANGELOG.md` | Modify | The protocol change |
| `scripts/mutation/clarify-scenario-questions-046.py` | Create | Mutations proving the fan-out and the scenario path |
| `specs/022-deterministic-runtime/data-model.md` | Modify | `askClarifyQuestion`'s fan-out and `scenario-path` |
| `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md` | Modify | Clarify resolves as well as reports |
| `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md` | Modify | The fan-out covers scenario questions |
| `.ductus/docs/agents/developing-ductus.md` | Modify | Its fan-out note covers scenario questions |
| `specs/009-scenario-targeting/spec.md`, `specs/009-scenario-targeting/plan.md` | Modify | Feature-level clarify resolves scenario questions |

Authored as 022 scenarios (each back-linking here):

| File | Action | Purpose |
| --- | --- | --- |
| `specs/022-deterministic-runtime/scenarios/scenario-question-parser-fix.md` | Create | Comment-aware parsing + widened placeholder guard |
| `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md` | Create | The sibling field, the gate check, the finding family, the rendering |
| `specs/022-deterministic-runtime/data-model.md` | Modify | New field on `read-spec`; new `blocked-by` variant; fifth `check-artifacts` family |
| `runtime/src/primitives/read_spec.rs` | Modify | Comment-aware parser, placeholder set, scenario-question field |
| `runtime/src/primitives/check_review_gate.rs` | Modify | Third ordered check |
| `runtime/src/primitives/check_artifacts.rs` | Modify | `scenario-open-questions` family |
| `runtime/src/primitives/dashboard.rs` | Modify | Column suffix, Next Action override, callout |
| `framework/commands/target.md` | Modify | Feature-level readout of outstanding scenario questions |
| `framework/commands/status.md` | Modify | Column, override, callout rendering rules |
| `framework/commands/implement.md` | Modify | Completion-gate step names the third check |
| `framework/commands/analyze.md` | Modify | New family in the markdown-only reference + `--fix` behavior |

## Trade-offs

**Two specs instead of one.** The requirement and its implementation live apart, so a reader of 022's scenarios must follow a back-link to learn why. Accepted: 022 owns the runtime core and its shared surfaces (`AGENTS.md`, Workflow), and duplicating the rationale would drift. The back-links are the mitigation.

**046 cannot reach `done` before 022's scenarios do.** Its criteria are verified against behavior 022 produces. This is real coupling, not an artifact of how it was written — and adding those scenarios to a `done` 022 reopens it to `in-progress`, exercising the very back-edge this spec's first resolved question affirms.

**Fixing a pre-existing parser bug inside a feature change.** The comment-awareness fix is not strictly part of "make scenario questions visible" and could have been a standalone bug fix. Folded in at the owner's direction during planning (`55931e53`, 2026-07-30) because the gate is unsafe to ship without it. Cost: the diff carries a change whose motivation lives in this spec rather than in a bug report.

**The gate blocks on a condition the contributor may not have authored.** A scenario written by someone else can block your `done`. Accepted — that is the intended semantics of "the spec is not complete while its scenarios carry questions" — but it makes the blocked message's scenario naming load-bearing rather than cosmetic.

**Rejected: a separate `check-scenario-questions` primitive.** Cleaner isolation, but it would add a second call site to the completion gate and a second place for the "is it blocked?" question to be answered. Extending `check-review-gate` keeps one gate, one verdict.

**Rejected: making the parser fix its own spec.** Correct in principle and it would let the bug fix ship immediately, but it puts a hard dependency between two unshipped specs for a small change: it landed as 33 added and 7 removed lines of code in `read_spec.rs`, beside 112 lines of tests (`8c4ead71`'s hunks, split at that file's `#[cfg(test)]` line).

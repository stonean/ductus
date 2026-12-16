# 041 — Spec Directory Pruning Plan

Implements [041 — Spec Directory Pruning](spec.md).

## Overview

Ship `/{project}:prune` as a thin command over deterministic runtime
primitives: `prune-tasks`, which reduces `tasks.md`, and `prune-plan`, which
finds the `plan.md` sections outside the design record and removes the ones
the operator confirms; under `--project`, `prune-project` reduces the four
project files (below), and since spec 086 `prune-review` drops the
`review.md` entries the spec does not own. Each does all the mechanical work — parse, classify,
gate, and write atomically — and return compact summaries that never carry a
file body. The command owns judgment only: resolve the session target (or walk
the corpus under `--all`), render the preview, move a plan section's durable
pieces to their homes, take each confirmation, and call each apply pass.
`/{project}:analyze` reports plan sections outside the record through
`prune-plan`'s preview, so one classification and one finding key serve both
commands. The rule behind the plan half — a plan records the design as it
stands — lands in the constitution and the plan template. Parsing reuses the
existing `tasks.md` machinery so `prune-tasks` sees exactly the task set
`read-tasks` and `mark-task` see. See [data-model.md](data-model.md) for both
segmentations, both classifications, and the request/response schemas.

## Technical Decisions

### Reuse the `tasks.md` parser — no new grammar

`prune-tasks` builds its segmentation from the shared helpers in
`runtime/src/primitives/mod.rs`: `detect_tasks_structure` (Flat → task level
2, `## N.`; Phased → task level 3, `### N.` under `## …` containers),
`parse_atx_heading`, `split_numbered_heading`, `SkipScanner`, and
`checkbox::find_checkbox_line`. Phase tracking is inline rather than through
`iter_phase_ranges`, because the empty-phase-drop rule needs the governing
phase as an index into the block list rather than as a line range.
A task section's line range terminates at the next heading whose level is
`<= task_level` — the same rule `mark-task`'s `locate_task_range`
(`runtime/src/primitives/mark_task.rs`) uses. This guarantees the
section-boundary grammar the spec deferred to the plan matches every other
tasks primitive; no separate parser is introduced.

### Segmentation → classification → rebuild

The `run` function performs three passes: (1) segment the file into a
preamble and an ordered list of phase-heading / task-section blocks; (2)
classify each task section — `Spent` (≥1 checkbox, all checked), `Pending`
(any unchecked), `NoCheckbox` (zero checkboxes, always preserved); (3) rebuild
the output per mode. Classification counts checkboxes via
`checkbox::find_checkbox_line`, which already skips `- **Done when**:` lines.
The classification table and block model are specified in
[data-model.md](data-model.md). Classifying in a pass of its own computes each
section's class once, from its checkboxes alone, for both modes, so an apply,
which recomputes, reduces the file as its preview did; and since each block
owns its lines, keep-pending rebuilds by concatenating the survivors
(data-model.md, `struct Block`).

### One primitive, two modes, an `apply` flag

`prune-tasks` takes `feature`, `reset: bool`, `force: bool`, `apply: bool`,
plus `all: bool` (see *`--all` repeats a one-spec reduction per spec*).
`apply: false` is a pure preview — it computes the segmentation,
classification, and gate decision and returns the compact summary (counts,
per-section classification, size before/after) **without writing and without
ever returning the file body**. `apply: true` recomputes and writes the
reduced `tasks.md` by a tempfile + rename guarded against a concurrent writer
(*An apply refuses a file that changed since it read it*). Keeping
the body inside the runtime on both passes is the token-reduction contract
that motivated making the primitive do its own write (resolved
runtime-eligibility question). The command calls preview → renders summary →
confirms → calls apply; the confirmation gate is preserved without
round-tripping the file through model context. `prune-plan` follows the same
preview → apply shape.

### keep-pending vs reset output

- **keep-pending** (`reset: false`): emit the preamble verbatim, keep every
  `Pending`/`NoCheckbox` section verbatim, drop every `Spent` section, and in
  phased files drop a `## …` phase container the reduction empties — one that
  governs at least one task section, every one of them dropped. A phase that
  governs no task section is kept: the prune did not empty it. Seams
  normalize to a single blank line with one trailing newline so the result is
  `markdownlint`-clean. When no section is spent the output equals the input,
  flat or phased → `nothing-to-prune: true`, no write.
- **reset** (`reset: true`): emit the file's existing first `# …` heading
  followed by a canonical empty-tasks body — a constant equal to
  `framework/templates/spec/tasks.md` with its own H1 removed (the intro line
  and guidance comment). A unit test asserts the constant matches that template
  body so they never drift. A file with no `# …` heading fails
  `malformed-tasks` and writes nothing. The constant carries the template's
  whole guidance comment, its handoff-note guidance (below) included.

The pinned body and the dropped emptied phase are each argued under Trade-offs.

### A pruned task number is never reissued

`tasks.md` carries a `next-task:` frontmatter counter (shape and rules:
`data-model.md` §The `next-task:` counter). Chosen over deriving the mark from
`tasks.md`'s git history, which a shallow clone would under-count silently, and
over citing tasks by title, which depends on every author remembering to. The
choices the scenario left open:

- `append-task` advances the counter only where the file has one and never
  creates it. A never-pruned file then stays byte-for-byte what an append has
  always written, and the counter appears with the first prune, the only event
  that can lower the highest number.
- A `--reset` keeps the whole frontmatter block, not the counter alone, since
  the block precedes the `# …` heading the reset already preserves. Both
  modes read the block whole and unscanned, so a `#` line in it is a comment,
  never the heading, and the block comes back byte for byte.
- A counter is never wrapped: a highest number of `4294967295` leaves none to
  write past it, so `prune-tasks` and `append-task` refuse with
  `malformed-tasks` and write nothing.
- `/{project}:plan` keeps the counter too. Its step 7 writes each task through
  `append-task`, which numbers it from the counter, and
  `create-plan-artifacts`' replace carries the counter into the fresh template,
  raised past the replaced file's highest number and in the template's own
  line ending, while a file with no counter gains none, as `append-task`
  never creates one. The counter makes the replace a read-modify-write of
  `tasks.md`, guarded as the applies are (*An apply refuses a file that
  changed since it read it*), and a tasks template that is not UTF-8 is
  refused, never rewritten lossily. Each of these changes to the replace's
  written bytes and refusals is breaking within major version zero
  (`BE-COMPAT-001`), as `runtime/CHANGELOG.md`'s `[Unreleased]` entry states.
  Chosen over telling the host to start
  at the counter, which works only while every host reads it (§design-principles).
  Cost: step 7 makes one `append-task` call per task where it wrote
  `tasks.md` once, and plan's `ToolSearch` line loads `append-task`'s schema,
  5,183 characters (description plus compact input schema, from `ductus mcp`'s
  `tools/list`, 080's research method). Measured at `075ba70f` on 2026-12-16
  (`scripts/measure-command-cost.py --round --only plan --permissions adopter
  --specs 40`, Claude Code 2.1.348, `claude-opus-5-5`): the host sent each of a
  3-task breakdown's calls in a model message of its own, one step per
  task, and the run took 21 turns, 677,378 input tokens, 4,828 output tokens and
  $0.754 to step 9's gate.

All other `tasks.md` readers are line scanners that match headings and
checkboxes, so the block needs no change in them. Read at its source, that is
`read_tasks.rs`' `parse_tasks` and `unchecked_lines`, `owed_work.rs`' `describe_unchecked`
(behind `read-tasks`, `check-artifacts`, `decisions`, the review gate, the
review and analysis records, `check-owed-work` and `measure-reopenings`),
`mark_task.rs`, and `check_stuck.rs`' `first_incomplete_subtask_index`, each
matching ATX headings and checkbox lines through `SkipScanner`; `dashboard`'s
`has_tasks` reads only whether the file exists (`is_file`), and `validate-frontmatter`'s `artifact_kind`
has no row for `tasks.md`, so it is never checked as one. The block shifts
`first_incomplete_subtask_index`'s line index, so a prune that adds one reads to
`check-stuck` as the file having advanced, which a rewritten file has. A test
proves `read-tasks` and `mark-task` agree with and without it
(`the_counter_block_changes_nothing_the_other_readers_see`).

### A suffixed task number is a task

A task number is decimal digits and at most one lowercase letter before the
dot (`11`, `11a`); `split_numbered_heading` stays the one home of that
grammar, and `TaskNumber` holds what it reads. `read-tasks`,
`mark-task`, `prune-tasks`, `append-task`'s two guards and `check-artifacts`'
numbering check read through them. `append-task` numbers past the highest
digits, never writes a suffix, and reports `task-number` as a string, since a
guard may match `11a`. Chosen over refusing a suffix, which would make the
author renumber what inserting `11a` avoided, and so the grammar keeps one home
(scenario `a-suffixed-task-number-is-a-task`, Resolved Questions).

### Status gate for `--reset`

A confirmation prompt is reflexively accepted, so the gate is a deterministic
guardrail the runtime enforces on every invocation (spec, Resolved Questions).
When `reset` is true the primitive reads `spec.md` frontmatter `status`.
`status == done` (or `force: true`) → `gate: "allowed"`, proceed.
Otherwise → `gate: "blocked-needs-force"`, `applied: false`, no write — a
**domain outcome** carried in the result, not an operational error (matching
the `mod.rs` convention that domain results ride the struct). A single-feature
keep-pending call never reads `spec.md` (`status` omitted, `gate:
"not-applicable"`); an `all` walk reads each listed spec's status for its
line. The command surfaces a blocked reset by naming the status, pointing at
the keep-pending default, and mentioning `--reset --force`. Under `--all` the
gate is applied per spec, and `force` alongside `all` is refused before
anything is read.

### The design record is the plan template's `##` headings

The template's own headings are the record so the rule has one canonical
source, the template every plan starts from (§plan-phase).
`prune-plan` classifies a `##` section as design record when its heading,
trimmed and compared case-insensitively, is one of the plan template's own
`##` headings: Overview, Technical Decisions, Affected Files and Trade-offs,
always present, and Data Model, Open Questions Resolved and Cross-spec impact,
optional. The set is a constant compiled into the primitive, pinned to
`framework/templates/spec/plan.md` by a unit test that parses the template's
`##` headings and asserts equality — the same pinning the reset body uses, and
the same bounded divergence: an adopter's customized template does not apply. The template carries Trade-offs and
the three optional sections, each optional one marked to be omitted when it
does not apply, so it names every section `/{project}:plan` fills, Data Model
and Trade-offs among them (`framework/reference/plan.md` §Create the plan
step 2).

### `prune-plan` — fence-aware sections, digest-guarded removal

Segmentation feeds every line through `SkipScanner`
(`runtime/src/primitives/mod.rs`, `struct SkipScanner`), so a `##` inside a
fenced block or an HTML comment is not structure. Fences occur: this
repository's 60 plans hold 7 `##` heading lines inside fenced blocks, across
010, 026 and 027, and a scan that counted them as sections would propose
removing text that is not a section at all. None sits inside a real HTML
comment, and the comment test has to ignore a delimiter in code font, as
`SkipScanner`'s does: 058's plan mentions `<!-- Rules:` in code font ahead of
its last three sections, which a test blind to code spans would read as a
comment hiding them.
A section is a level-2 heading from `parse_atx_heading` and every line up to
the next heading at level 2 or above outside a skipped region; `###` and
deeper stay inside their parent, and a `#` heading opens a structural block
that is always kept. Lines before the first heading are the preamble and are
always kept.

Each section outside the record is reported with its `heading`, its `ordinal`
(position among all `##` sections), `lines`, `bytes`, a sha256 `digest` of the
section's text, its `finding` (below), and `decided`; the result adds the
spec's `status` and `sections-examined`, the count of `##` sections read, so
an empty list over no sections reads differently from one over sections all
in the record. Preview returns only this summary. Apply takes
`remove: [{heading, digest}]` and removes exactly those sections; if any
listed section's current digest differs, or no section carries that heading,
the whole apply is refused as the domain outcome `stale-sections` and nothing
is written, because the host's moves were judged against the text it read.
An apply with nothing listed, a list without an apply, and a listed
design-record heading are refused before anything is read, the last because
prune never removes a design-record section. Seams normalize as
keep-pending's do, through a renderer the two primitives share in `mod.rs`,
and the write is the guarded one (*An apply refuses a file that changed since
it read it*). `apply` and `remove` default, as
`prune-tasks`' `apply` does (`PruneTasksArgs.apply`, `#[serde(default)]`), so
a dispatch with neither argument is always a preview.

A feature with no `plan.md` is the domain outcome `missing`, not an error:
`/{project}:analyze` dispatches the preview on every spec, a spec below
`planned` has no plan, and the exec walker halts on a primitive error
(`runtime/src/interpreter/mod.rs`, `handle_primitive`, which emits an `error`
envelope and ends the walk `Errored`) — so an error would stop every exec
analyze of a `draft` or `clarified` spec, the `analyze-basic` fixture among
them.

### One finding key serves the advisory and prune

`plan_section_finding(heading)` returns the family `plan-record` and the
message `plan.md §{heading} is outside the design record`. `write-analysis`
keys a finding `{family} — {message}` (`runtime/src/primitives/write_analysis.rs`,
`finding_key`), so the stored key is fully determined by the heading.
`prune-plan` reads `analysis.md`'s stored decisions with `read_decisions`
(`runtime/src/primitives/decisions.rs`) and sets `decided: true` for a section
whose key has a stored `waived` decision by a person, compared with `same_key`. A
decision analyze re-matched by judgment keeps its original key (058's
`decision-key`), so a key that no longer matches is left `decided: false` for
the host to match the way `/{project}:analyze`'s stored-decision step does,
before it proposes the section.

### The reopen trigger is computed from the diff

`prune-plan`'s result carries `reopen-required` on every call against a
`done` spec, and omits it otherwise — absent is not computed, never `false`.
It is true when `tasks.md` adds an unchecked checkbox — holds an unchecked
checkbox line, trimmed, more times than it does at HEAD, so a box moved or
re-indented adds nothing — the preview's prediction of whether the moves add owed work. An
edit to `plan.md` never sets it, whatever it changes: §spec-lifecycle gives a
`plan.md` or `tasks.md` edit adding no unchecked task no back-edge
(`scenarios/a-plan-edit-does-not-reopen-a-done-spec.md`). A preview computes
it over the tree as it stands, so a reopen that edits made before the run
already require is known before the host writes anything. An apply computes it over the tree it leaves, whether
or not the removal was refused, because the host's moves are already on
disk, and before its own write, so an apply that cannot read HEAD writes
nothing. Both read HEAD through one shared reader, promoted from the private
`read_blob_at_head` in `runtime/src/primitives/check_stuck.rs` into `mod.rs`
and built on `ProjectRepository`, so a project in a repository subdirectory
resolves correctly (the 059 convention). A `tasks.md` absent at HEAD holds no
box, so each one written since is new. The command, not the primitive,
performs the reopen with `set-status` (`from: done`), so status mutation stays
in the one primitive that guards it.

### `--all` repeats a one-spec reduction per spec

Both primitives take `all: bool`; exactly one of `feature` and `all` is
required, and anything else is refused with the existing `MissingArgument` /
`InvalidArgument` variants. The walk is `list_feature_dirs` in
`feature_dir_cmp` order (both in `runtime/src/primitives/mod.rs`) —
sequential and branch-scoped directories alike. The result carries
`examined`, a `features` list with one entry per spec that has something to
report — each beside its `feature` — and `skipped` naming each
feature without the artifact (`no-tasks-file`, `no-plan-file`) or whose
directory's name is not UTF-8 (`name-not-utf8`); a spec with
nothing to report is omitted and counted in `examined`. For `prune-plan`,
something to report is a section outside the record, or `reopen-required`
true on a `done` spec: such a spec is listed even with no such section or no
`plan.md`, so a reopen that edits made before the run require reaches the
corpus preview, and `no-plan-file` names only a spec with no `plan.md` and
nothing else to report. Each result keeps an object root so every peer gets
it structured: rmcp 3.11.0, the version locked when this was decided, allows another root
(SEP-2106) but strips a non-object output schema and structured result for a
peer on an older protocol (`strip_non_object_output_for_legacy_peer`,
`src/model.rs`), leaving that peer a text block. So each
result is one struct with two flattened, optional halves — the
single-feature summary, on the wire exactly as before, or the walk — and
because the halves share one key space no key may sit in both, which is why
`prune-plan`'s section count is `sections-examined`. A `prune-tasks` walk
lists each spec as a compact line — gate, status, applied, counts, sizes and
path — rather than its summary: the per-section records would carry every
task section in the corpus — 842 of them and 161,841 bytes over this
repository's 60 specs when the walk was built, past the MCP output cap and
against the token-reduction contract — where the lines came to 15,373 bytes.
The line carries `status` for every spec, keep-pending included, because only
a `done` spec can be reopened and the corpus preview prices each row by it. A
`prune-plan` walk keeps full summaries, since the host judges each section by
heading. Either way a walk never carries a file body or a section's text: a
`prune-tasks` walk carries one fixed-shape line per listed spec, and a
`prune-plan` walk a summary only for a spec with something to report, with
per-section metadata only, so its size grows with the number of specs and of
sections outside the record, never with file sizes. No client pagination is
provided, and the lists either primitive returns that grow with the corpus (a
single feature's `sections`, a walk's `features` and `skipped`) are held to
`[artifacts] read-size-bytes` through a `lists-file`, as `ductus prune-tasks
--help` and `ductus prune-plan --help` state (`BE-PAYLOAD-001`). The lists that are
not held each echo the caller's own input and so are bounded by it: `prune-plan`'s
`stale-sections`, and `prune-project`'s `stale-entries`, `created` and `kept`
(the `remove`, `replace` and `create` lists the caller sent). `prune-project`'s
`entries` and the search's `outside-project` and `unreadable` move to a
`lists-file` as its data model states, and its `written` and `refused` name at most the four project
files.
`prune-tasks` with `all` and `apply` writes every feature's
reduction under one confirmation; `prune-plan` with `all` is preview-only and
refuses `apply`, before it checks the `remove` list, because each plan
section is a per-spec judgment. This is the batch shape
`/{project}:analyze --all` already has — the same one-spec operation repeated
per spec, never one operation spanning two — so it does not contradict
`docs/slash-commands.md`'s rule that a two-spec operation is its own command;
that page's wording is sharpened to draw the distinction.

### Command layer — judgment, moves, and confirmation

`/{project}:prune` resolves the session target (erroring to
`/{project}:target` when none) unless `--all` is given, maps
`--reset`/`--force`/`--all` to the primitive args, and calls both previews.
It renders one preview: per artifact, the classification and size
before → after, plan sections kept because `analysis.md` decided them, and —
under `--all` — one row per spec with its status. The `tasks.md` reduction is
confirmed through `gate-confirm` and applied. Then, per undecided plan
section, the host reads the section with its own file tools, proposes where
each durable piece goes (a Technical Decisions entry, the home `prune.md`
step 9 routes project-only knowledge to, a pending task) and what is
dropped, and confirms the moves and the removal together, naming the reopen
the moves imply on a `done` spec. A reopen the preview reports — edits made
before the run already require it — is named in the preview, before
anything is written. On confirmation the host writes the moves and calls
`prune-plan` apply with that section's heading and digest. The reopen is
decided on a fresh reading: once the run has finished writing to a `done`
spec, the command invokes `check-owed-work` for that feature and calls
`set-status` only when that result reports `owes: true`. A reopen named earlier is then
performed; one nothing named — a move whose effect the host misjudged — is
asked about before the flip, never performed silently; and one the preview
named that `check-owed-work` no longer reports owed, such as a `--reset` that
removed the unchecked boxes it came from, is not performed. A spec the run
wrote nothing to keeps its status. A declined section is skipped
for that run, and the prompt names a fold under a design-record heading as the lasting keep.
The write surface is `tasks.md`, `plan.md`, `review.md` through `prune-review`
(spec 086), the home `prune.md` step 9 routes
moved project-only knowledge to, and status through `set-status`; knowledge that holds more widely is named
for the operator to route where §drift-prevention's *Shared knowledge stays
in git* sends it, and never written by prune. A missing `tasks.md`
stops the run with the "run `/{project}:plan`" directive only when there is
no plan either; with a plan, the plan half runs and the missing task list is
reported.

### `/{project}:analyze` reports every section outside the record

A new analyze step — step 16, after the grounding scan and before the stored
decisions, the one position that leaves steps 1–15 and every citation of them
unchanged — invokes `prune-plan` against the feature, with no `apply`, on a
spec at `planned` or later, and records **every** section it reports as an
advisory finding with the result's family and message — decided sections
included. Reporting only undecided sections would expire their stored
waivers: `process-decisions` drops a decision whose key does not fire on an
unrestricted run (`runtime/src/primitives/process_decisions.rs`, the
`expired` outcome), after which prune would propose the section again. Firing
every section lets the stored-decision step match the decided ones, so they
count as waived and nothing is asked. The exec walker binds a step's
arguments from its context (`runtime/src/interpreter/mod.rs`, the `call!`
macro), so the step dispatches with the feature and no `apply` — a preview.
The exec walker's analyze tally counts each section on a `planned`-or-later
spec as advisory (`runtime/src/interpreter/analyze_tally.rs`), as it counts
every detection step's findings, so an exec record states them. Steps 17–22
follow it, and every present-tense citation of them names those numbers.

### Constitution, templates and docs

Each edit follows one of the spec's *Framework consistency* alignments, so the
governing text states the durability classes the primitives act on.

- **Constitution.** §plan-phase states that a plan records the design as it
  stands, that the design record is the template's `##` sections and the only
  place a plan's claims live, and where every other kind of content goes.
  §tasks-phase's closing sentence stops saying `/{project}:prune` touches
  neither `plan.md` nor `data-model.md`, and says handoff notes go on the
  pending task they concern. §implement-phase's *nothing durable goes in a
  review record's body* gains the clause that a triage is not a record: each
  finding is dispositioned in the run, an undecided one is recorded as
  undispositioned and re-detected, and planned fixes are tasks.
- **Templates.** The plan template gains its sections (above) and a guidance
  comment on what stays out of a plan. The tasks template's guidance comment
  says a task body may carry working notes, that an ordering note goes on the
  task that must wait, and that a note is prose, never a checkbox. Both ship
  to adopters with the `update` strategy (`framework/bootstrap/ductus.md`,
  *ductus-owned shared files*), so no migration is needed.
- **Command sources.** `framework/commands/prune.md` is rewritten for the
  spec-directory scope, stored waivers, the reopen, and `--all`.
  `framework/commands/analyze.md` gains the new step, and its reference a
  `plan-record` section. `scripts/gen-help-tables.sh` carries prune's new
  description.
- **Docs.** `docs/slash-commands.md` sharpens the flag-versus-command rule and
  rewrites the `/prune` entry, whose "One spec." and single-artifact scope go
  false; `docs/analyze.md` names the new advisory; `README.md`'s `/prune`
  line follows.

### Error taxonomy

An expected state rides the result as a domain outcome, so a walk goes on and
the exec walker never halts on one (`missing`, above); only a fault is an error.

Before any path is opened, `feature` passes `validate_no_traversal`
(`runtime/src/primitives/mod.rs`), the lexical check every primitive that
joins a caller-supplied `feature` into a path runs: an empty value, an
absolute or rooted path, a drive or UNC prefix, or a `..` component is
refused with `InvalidPath`. It must then name an existing directory under the
spec root, else `FeatureNotFound`. `validate_feature_argument` also refuses, with
`InvalidPath`, a symbolic link on the feature's path or under its directory that
resolves outside the project; a link that stays inside is followed.

`spec.md` frontmatter and `analysis.md`'s `decisions:` list are read with
`serde_norway`, a data-only YAML parser that deserializes into typed structs
and constructs nothing from tags — the safe-loading mode BE-INPUT-008 asks a
spec to name.

`TasksFileMissing { root, feature }` and `MalformedTasks { path, reason }`
serve `prune-tasks`, and `MalformedTasks` serves `append-task` and
`create-plan-artifacts`' replace too; `prune-plan` adds no variant, since a missing plan is its
`missing` outcome. `FeatureNotFound` is reused for a missing feature dir;
`MissingSpecFile` / `StatusFieldMissing` when a status read fails;
`MissingArgument` / `InvalidArgument` for `prune-plan`'s `remove`/`apply`
pairing and a listed design-record section, and for the `feature`/`all`
exclusivity, `force` with `all`, and `apply` with `all` on `prune-plan`;
`Yaml` for `spec.md` frontmatter or an `analysis.md` decisions list that does
not parse; `Git` for a HEAD the reopen trigger cannot read; and
`ChangedSinceRead { path }` (`changed-since-read`) when an apply's file changed
between its read and its write. A digest mismatch is the `stale-sections` domain
outcome, not an error. Each error
writes nothing to the spec it fires on; an applying `prune-tasks` walk keeps
the reductions it already wrote to the specs it reached before the error, and
running the walk again resumes.

### Runtime wiring (fully-wired primitives)

`prune-tasks` is wired through all seven registration sites so it is callable
from the CLI, MCP, and the `ductus exec` walker, since MCP is the seam
(§runtime-boundary, principle 5) and each surface reaches a primitive only
through its own site, and `prune-plan` takes the same seven:

1. `schema/primitives.rs` — the Args / Result / section-record / enum types
   (kebab-case serde, `clap::Args` on the args struct) + a round-trip serde
   test per primitive.
2. `primitives/prune_tasks.rs`, `primitives/prune_plan.rs` — the `run`
   functions + inline `#[cfg(test)]`.
3. `primitives/mod.rs` — `pub mod` lines, the error variants, the promoted
   HEAD-blob reader, and the block renderer both primitives share.
4. `main.rs` — args import, `Command` arm, dispatch.
5. `mcp/server.rs` — the name in `TOOL_NAMES` + a `#[tool]` async method.
6. `interpreter/mod.rs` — the `dispatch_primitive` arm.
7. `schema/registry.rs` — the `PRIMITIVE_REGISTRY` entry, which
   `parser/mod.rs`'s `PRIMITIVE_NAMES` aliases.

An eighth site is `prune-plan`'s alone: its arm in the exec analyze tally.
Then add `prune-plan` to `framework/runtime-tools.txt` and run
`scripts/gen-configure-mcp.sh` followed by `scripts/gen-claude-commands.sh`.
`runtime/tests/mcp.rs` holds the manifest set-equal to the registry, and
`main::tests::every_registry_primitive_has_a_clap_subcommand` pins the CLI.

### An apply refuses a file that changed since it read it

The `prune-tasks`, `prune-plan` and `prune-project` applies are read-modify-writes, as spec 086's `prune-review` apply and `create-plan-artifacts`' replace of `tasks.md` are, so each guards the window between its
read and its rename (`BE-TXN-002`): an `append-task`, `mark-task` or other
writer landing in it must not be dropped. The guard is the shared compare before
persist in `runtime/src/primitives/mod.rs` (`ReadSnapshot`), and 022's plan
states its strategy and rationale (`BE-LOCK-001`), the lock order, timeout and
hold bound (`BE-LOCK-002`) and the residual. Each apply reads through
`ReadSnapshot::read`, so what it compares against is what it read, and writes
through `write_if_unchanged`.

A refusal is the handling path `BE-TXN-004` asks for: report the conflict, and
the host re-runs the command against the file as it now is.

- **`prune-tasks`, one feature** — the `changed-since-read` error, nothing
  written. **A walk** reduces every spec before it writes any, then writes each
  and lists a refused spec in `skipped` with reason `changed-since-read`; the
  other specs stand written, and its `features` say which.
- **`prune-plan`** — the `changed-since-read` error. It differs from
  `stale-sections`, which is a changed *listed section* and a domain outcome
  inside the result; a change anywhere else in the file leaves every listed
  digest matching and only the compare sees it.
- **`prune-project`** — a refused file goes in `refused`, the files rewritten in
  `written`, and the apply goes on to the rest, so each file's move stands or
  falls on its own file. `applied` is `false` once any file is refused. A home to
  `create` is written with `write_new_atomic`, which never replaces a file, so
  it needs no snapshot: one that appeared since the apply looked is `kept`.
- **`create-plan-artifacts`' replace of `tasks.md`** — the counter it carries is
  read from the file it writes over, so it reads `tasks.md` through
  `ReadSnapshot::read`, counter or not, since a prune can add one after the
  read, and writes it first: the `changed-since-read` error leaves every
  artifact as it was. `plan.md` and `data-model.md` are overwritten from their
  templates unread, so no update of theirs can be lost.

### `prune-project` — the four project files

`/{project}:prune --project` (scenario `prune-walks-the-project-files`, for 075) reduces `AGENTS.md`, `system.md`, `events.md` and `errors.md`. It is split as the plan walk is: a primitive segments, digests, searches and writes, and the host proposes each entry's home by 075's definitions. The entry grammar, the schema and the errors are in `data-model.md` §`prune-project`.

- **A primitive of its own, not a mode of `prune-plan`.** Its unit is an entry in one of four project-level files, not a design-record section of one feature's plan, and it takes no feature.
- **Never the text.** A preview returns locators, sizes and digests, as `prune-plan` does. An apply refuses the whole write when any listed entry changed since the preview, because the host judged its moves against the text it read.
- **The literal search runs in the runtime.** Without it, whether a catalog entry is still true would rest on the operator's memory. It reads each tracked file once, outside the spec-root, and reports hits per identifier. A repository that cannot be opened is `unavailable`, never zero hits.
- **Homes are created from compiled-in templates.** An adopter's tree holds no copy of the project templates, since `/ductus` installs each as the file itself: `framework/bootstrap/ductus.md` §Project-specific shared files (strategy: create) maps `framework/templates/project/system.md`, `errors.md` and `events.md` to `specs/system.md`, `errors.md` and `events.md`, and only the spec templates land under `specs/templates/`. So the bodies are constants pinned to `framework/templates/project/*.md` by unit tests, as the `--reset` body is pinned to the tasks template. A template edit and its constant change in one commit.
- **Seams.** An apply collapses blank lines only at the seams it changed, so the rest of an adopter's `AGENTS.md` is never reformatted.
- **Every open is contained** (BE-INPUT-004; 075's analysis deferred it here). Each open goes through `validate_contained` against the project root: a project file that is, or lies under, a symbolic link leaving the project reads `outside-project` and is neither read nor written; a tracked file the search would read through one is left unread and named in the search's `outside-project`, and one whose read fails is named in its `unreadable`, so neither reads as searched (`QUAL-CLAIM-001`); every `create` home is checked before an apply writes anything and a refused one fails the whole call, so no half an apply is left; a rewrite re-checks its path under the write guard's re-read (*An apply refuses a file that changed since it read it*).
- **Host judgment** follows the scenario. A procedure goes to a part under `.ductus/docs/agents/` or a README (spec 087), and a skill is named but never written. A one-feature decision goes to a spec's Resolved Questions or an existing scenario, and an edit that leaves a `done` spec owed work, as `check-owed-work` reads it, is named first. An every-adopter entry is checked against the installed framework. Step 9 routes plan-section knowledge the same way.

### Title and slug

The spec is titled *Spec Directory Pruning*, for its spec-directory scope,
while its directory stays `041-task-pruning`: a rename is a corpus sweep that
buys nothing here.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `specs/041-task-pruning/data-model.md` | Edit | `prune-plan` segmentation, classification and schema; `all` on both primitives |
| `specs/041-task-pruning/spec.md` | Edit | Body corrections and new criteria |
| `runtime/src/schema/primitives.rs` | Edit | `PrunePlanArgs`/`PrunePlanResult` types; `all` on `PruneTasksArgs`; round-trip tests |
| `runtime/src/schema/registry.rs` | Edit | `prune-plan` in `PRIMITIVE_REGISTRY` |
| `runtime/src/primitives/prune_tasks.rs` | Edit | `all` walk; reset constant follows the tasks template; status reader and size shared with `prune-plan` |
| `runtime/src/primitives/tasks_counter.rs` | Create | The `next-task:` counter: read, set, and the highest number present, shared by `prune-tasks`, `append-task` and `create-plan-artifacts` |
| `runtime/src/primitives/append_task.rs` | Edit | Assigns the larger of the counter and the highest present plus one, and advances a counter the file carries |
| `runtime/src/primitives/create_plan_artifacts.rs` | Edit | A replaced `tasks.md` keeps its `next-task:` counter, raised past its highest number, in the template's line ending, written first through the guard |
| `runtime/tests/plan_command.rs` | Create | `/{project}:plan`'s step 7 writes each task through `append-task` |
| `runtime/tests/crlf_preservation.rs` | Edit | The counter block a replace adds keeps a CRLF template's ending |
| `framework/commands/plan.md`, `framework/reference/plan.md` | Edit | Step 7 writes each task through `append-task`; a replace keeps the counter |
| `scripts/mutation/pruned-task-number.py` | Create | Mutations proving the counter's tests |
| `runtime/src/primitives/prune_plan.rs` | Create | Segmentation, classification, finding key, digest-guarded removal, reopen trigger |
| `runtime/src/primitives/mod.rs` | Edit | `pub mod prune_plan;`, the promoted HEAD-blob reader, the shared block renderer, the hex encoder the section digest uses; `TaskNumber` and the suffix grammar; `ReadSnapshot`, the compare-before-persist guard the three applies write through, and `PrimitiveError::ChangedSinceRead` |
| `runtime/src/session.rs`, `runtime/src/schema/paths.rs` | Edit | `lock_compare_and_set`, the lock the guard holds across its re-read and rename, and its path |
| `scripts/mutation/compare-and-set-041.py` | Create | Mutations proving the guard's tests, each apply's refusal test and the replace's |
| `runtime/src/primitives/mark_task.rs` | Edit | `heading_task_number` reads the number through the shared grammar |
| `runtime/src/primitives/read_tasks.rs` | Edit | Its tests list a suffixed task |
| `runtime/src/primitives/check_artifacts.rs` | Edit | Numbering compared by `TaskNumber` |
| `framework/reference/analyze.md` | Edit | Task consistency states the grammar and order |
| `scripts/mutation/suffixed-task-number.py` | Create | Mutations proving the suffixed-number tests |
| `runtime/src/primitives/check_stuck.rs` | Edit | Calls the promoted HEAD-blob reader |
| `runtime/src/primitives/analyze_subjects.rs` | Edit | Its hex encoder moved to `mod.rs`; `prune-plan` named among `analysis.md`'s readers; a `done` spec's freshness ignores an in-place `plan.md` or `tasks.md` edit |
| `runtime/src/primitives/check_artifact_size.rs` | Edit | A `plan.md` trim on a `done` spec does not reopen it |
| `scripts/mutation/plan-edit-takes-no-back-edge.py` | Create | Mutations proving the plan rule's tests |
| `runtime/src/primitives/write_analysis.rs` | Edit | `finding_key_of`, the key builder `prune-plan` shares |
| `runtime/src/interpreter/analyze_tally.rs` | Edit | The `plan-record` advisory in an exec analyze record |
| `runtime/src/schema/status.rs` | Edit | Names the tally as a consumer of the `planned`-onward set |
| `runtime/src/main.rs` | Edit | CLI subcommand for `prune-plan` |
| `runtime/src/mcp/server.rs` | Edit | `TOOL_NAMES` entry + `#[tool]` method |
| `runtime/src/interpreter/mod.rs` | Edit | `dispatch_primitive` arm |
| `runtime/tests/golden/analyze-basic.jsonl` | Re-bless | Analyze's new step renumbers the walk |
| `specs/058-findings-route-at-discovery/scenarios/*.md`, `specs/058-findings-route-at-discovery/plan.md`, `specs/060-exec-analyze-assesses-each-loaded-rule/spec.md`, `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`, `specs/022-deterministic-runtime/scenarios/exec-analyze-derives-its-list-seeds.md` | Edit | Analyze's steps 16–20 are 17–21 |
| `specs/058-findings-route-at-discovery/review.md` | Refresh | The digest the renumbering stales |
| `framework/runtime-tools.txt` | Edit | Manifest entry `prune-plan` |
| `framework/bootstrap/configure/*.md` | Regenerate | MCP allow-blocks (via `gen-configure-mcp.sh`) |
| `framework/constitution.md` | Edit | §plan-phase rule; §tasks-phase sentence; §implement-phase triage clause; §spec-lifecycle's plan rule |
| `framework/templates/spec/plan.md` | Edit | Trade-offs and optional sections; what-stays-out comment |
| `framework/templates/spec/tasks.md` | Edit | Working-notes guidance |
| `framework/commands/prune.md` | Edit | Spec-directory scope, waivers, reopen, `--all` |
| `framework/commands/consolidate.md` | Edit | 041's broadened title in its link |
| `framework/commands/analyze.md` | Edit | The `prune-plan` step and `plan-record` reference |
| `scripts/gen-help-tables.sh` | Edit | Prune's description |
| `framework/commands/help.md` | Regenerate | Help table |
| `.claude/commands/ductus/*.md` | Regenerate | Materialized commands |
| `docs/slash-commands.md` | Edit | Flag-versus-command rule; `/prune` entry |
| `docs/analyze.md` | Edit | The `plan-record` advisory |
| `README.md` | Edit | `/prune` line |
| `AGENTS.md` | Edit | Runtime-ownership routing matches practice |
| `runtime/CHANGELOG.md`, `runtime/Cargo.toml`, `version` | Edit | Release |
| `runtime/src/primitives/prune_project.rs` | Create | Project-file segmentation, literal search, digest-guarded apply, compiled-in home templates |
| `scripts/mutation/prune-project.py` | Create | Mutations proving `prune-project`'s tests |
| `scripts/mutation/prune-project-containment.py` | Create | Mutations proving `prune-project`'s containment tests |
| `scripts/mutation/prune-plan-bounded.py` | Create | Mutations proving `prune-plan` bounds one feature's sections and halts on a malformed read size before a write |
| `scripts/mutation/prune-result-keys.py` | Create | Mutations proving a prune result's `form` and `lists-file` survive a round trip and its bound judges the result as sent |
| `runtime/src/schema/descriptions.rs` | Edit | `PRUNE_PLAN`, `PRUNE_TASKS`, `PRUNE_PROJECT`, `APPEND_TASK` and `CREATE_PLAN_ARTIFACTS` descriptions |
| `runtime/tests/mcp.rs` | Edit | Pins each description detail 041's data model points at |
| `scripts/mutation/review-022-task-43.py` | Edit | 022's M3 re-anchored on `create-plan-artifacts`' write |
| `.ductus/reference/plan.md` | Regenerate | The installed copy of `framework/reference/plan.md`, by `scripts/gen-claude-commands.sh` |
| `framework/reference/prune.md` | Edit | What a step does with a result: the compiled reset body and heading set, decided sections, the reopen |

## Trade-offs

- **Section is the atomic unit; interiors are never edited.** Rejected
  stripping completed checkboxes out of still-pending sections: it would force
  renumbering and intra-section reference rewrites, dragging judgment into a
  mechanical primitive, and would discard the working context a half-done
  section's checked items provide. Cost: a long-lived section with many
  completed boxes and one straggler stays large until that box is checked.
  Accepted — that residue is small and self-clearing.
- **Primitive writes; preview never returns the body.** Rejected a
  preview-only primitive that hands the proposed content back for the agent to
  write: it round-trips the whole file through model context twice, defeating
  the runtime's token-reduction purpose. Cost: the primitive owns a write path
  (more surface than a pure computation) and the confirmation becomes a
  two-call preview→apply dance. Accepted — the summary-only contract is the
  point. The host does read a plan section it is judging, with its own file
  tools; judgment needs the text, and no write carries it.
- **Reset re-emits a canonical body constant.** Rejected reading the tasks
  template at runtime (adds a template-path dependency and a missing-template
  failure mode) and rejected preserving the working preamble verbatim (a
  normal filled file has already stripped the guidance comment, so it wouldn't
  satisfy "restores … heading plus guidance comment"). Cost: a constant that
  must track the template, guarded by a drift test. The design-record heading
  set takes the same trade.
- **A phase container keep-pending empties is dropped.** Rejected preserving
  it (leaves noisy empty `## Phase …` headings). Cost: a phase the user
  intends to refill loses its heading; re-planning re-adds it. Accepted —
  keep-pending targets a lean working set. A phase that governs no task
  section was not emptied by the prune, so it is kept, and a file with
  nothing spent comes back unchanged.
- **A sibling primitive, not a wider `prune-tasks`.** Rejected folding plan
  reduction into `prune-tasks`: its name, its byte-parity criterion (AC11) and
  its result shape are all about one artifact, and a plan reduction's apply is
  a list of host-chosen removals rather than a mode. Cost: a second pass through
  the seven registration sites, and a second schema. Accepted.
- **The advisory rides `prune-plan`, not a `check-artifacts` family.** The
  advisory judges one spec's plan, and a feature-specific check lives with its
  feature's primitive (`prune-tasks` here, 062's session primitives in 062), as
  `AGENTS.md`'s routing entry says. Cost: the advisory is documented in
  `framework/commands/analyze.md` and this spec's data model rather than beside
  the other families. Accepted.
- **Removal is digest-guarded.** Rejected removing by heading alone: a
  section edited between preview and apply would lose content the host never
  judged. Cost: a stale preview refuses the apply, and the run re-previews.
- **Known limitations.** Prune classifies tasks by checkbox state alone, so a
  section left fully checked but not actually merged (a mis-checked box) is
  treated as spent, matching every other tasks primitive's trust of checkbox
  state. `--reset --force` on a live spec can strand it with no runnable tasks
  until `/{project}:plan` repopulates — the deliberate, explicit escape hatch,
  not silent behavior. The design-record detector reads `##` sections only, so
  a journal nested under a design heading is not seen; the rule still applies
  there, and no heading test reaches it.

## Cross-spec impact

- **`052-spec-supersession-and-consolidation`** — its *One-spec and two-spec
  commands* said `prune` writes one spec, which `--all` falsified as written.
  052 now draws the distinction `--all` needs: a batch flag repeating a
  one-spec operation for every spec is not a two-spec operation, so `prune`
  stays among the one-spec commands. A `> **Signpost:**` there links back to
  this spec.

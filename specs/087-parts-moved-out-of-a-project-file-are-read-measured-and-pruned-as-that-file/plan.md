# 087 — Parts moved out of a project file are read, measured and pruned as that file Plan

Implements [087 — Parts moved out of a project file are read, measured and pruned as that file](spec.md).

<!-- This plan records the design as it currently stands, in the sections below
     and no others — they are its design record (§plan-phase). When
     implementation changes a decision, edit that decision's entry to say what
     is now true; never append a note that it changed, because git history
     already keeps what the plan said when. Everything else has a home that is
     not the plan: verification evidence in the commit that lands the task,
     contributor knowledge where §drift-prevention's "Shared knowledge stays
     in git" routes it, a finding's decision where the finding was
     dispositioned, and handoff notes on the pending task in tasks.md. `/{project}:analyze`
     reports any other `##` section as outside the design record. -->

## Overview

One runtime function defines a project file's parts and the integrity findings over them. `check-artifact-size`, `prune-project` and `resolve-constitutions` take their parts from it. `check-artifact-size` with `project-files` is the list `/plan` and `/analyze` read before judging a plan against a project file. The size check, the shipped hook and `/analyze`'s findings read the same result. `prune-project` walks parts as subjects and can move a pointer's target into a parts directory. `check-orphaned-references` reads the same definition to leave an absent parts directory unreported. The migration entry and this repository's own procedure file both use that move. The rest is text: command sources and references, the constitution, 075's routing table and the memory-routing block. Each owning spec's surface changes here, in the spec that requires it, and each owner links back (`AGENTS.md`, the shared-runtime-surface rule, owner 2026-11-04).

## Technical Decisions

### One definition of the part set

A new module, `runtime/src/primitives/project_parts.rs`, is the only enumeration of parts, so no two primitives can disagree about what a part is.

- **Parts directories.** `.ductus/docs/agents/`, `.ductus/docs/system/`, `.ductus/docs/events/` and `.ductus/docs/errors/` are under the project root, not the spec root. Each is keyed by the `ProjectFileKind` that `project_subjects` (`runtime/src/primitives/check_artifact_size.rs`) pairs with its file. `project_subjects` stays the four files.
- **A part** is a `*.md` regular file directly under one of them, listed in `scenario_name_cmp` order, the order `check-artifact-size` uses for scenarios. Any other file there is neither measured nor reported, except one that is a symbolic link leaving the project, which is unlisted, since whether it is a file or a directory is never probed (AC11; the agent's recommendation, adopted by the operator, 2026-11-26). A part that is, or lies under, a symbolic link leaving the project is `unreadable` and never opened, as a project file is (`leaves_project`; `BE-INPUT-004`).
- **Linkage.** Each project file's inline markdown links outside fenced blocks and HTML comments are resolved relative to that file. A part is linked when its own project file links it, since the index names each part (spec, *Parts*). A link from another project file is an ordinary link (spec, Edge Cases). The scan is `check-corpus-links`': `link_targets`, `link_file_part`, `link_base` and `lexical_join` in `runtime/src/primitives/check_corpus_links.rs`, the middle two taken out of its `classify` so a fragment, a scheme, a shape and a root-absolute target are judged once. Those helpers become `pub(crate)`, and are not copied. They run here the same way, except that a link in an HTML comment is skipped as one in a fence is, so nothing else widens (`QUAL-DELEG-001`).
- **Integrity findings.** Each carries a kind, a path and a runtime-worded message:
  - `missing-part`: a project file's link resolves into a parts directory, to no file. A link whose target cannot be looked up, as under a directory that cannot be searched, is not judged: that directory is reported unlisted.
  - `unlinked-part`.
  - `nested-file`: a markdown file at any depth in a subdirectory of a parts directory. The walk enters each directory once, by its canonical path, so a link to a directory already walked adds nothing.
  - `not-a-parts-directory`: a directory under `.ductus/docs/` other than the four, and other than `constitution/` in a project whose root holds `constitution.md`, which marks a shared constitution's own repository (the agent's recommendation, adopted by the operator, 2026-11-25; narrowed to that marker, the agent's recommendation, adopted by the operator, 2026-11-26). A root `constitution.md` that is a symbolic link leaving the project is never probed and marks nothing.
  - `not-a-part`: a markdown file directly under `.ductus/docs/` (AC20).
- **What could not be looked at.** A directory under `.ductus/docs/` that is, or lies under, a symbolic link leaving the project, or that cannot be listed, is returned as unlisted, never as one holding no parts. A part whose project file exists but cannot be read has unknown linkage, never an `unlinked-part` finding (`QUAL-CLAIM-001`).
- **A shared constitution's directory.** `{checkout}/.ductus/docs/constitution/` is listed by the same directory function. It gets no linkage and no integrity findings, because no command here judges another repository's index (AC17).
- **No parts.** With no `.ductus/docs/`, the module returns no part and no finding.

### `check-artifact-size` supplies the list (AC1, AC2, AC4–AC6, AC11, AC12, AC20)

With `project-files`:

- **Two new lists.** `project-files` stays exactly four records (063's data model, **Size**). Two new top-level lists, `parts` and `part-findings`, each with an inline count, join `oversized`, `skipped` and `notices` in the bounded set. They are inline while the result fits `[artifacts] read-size-bytes`, and in `lists-file` past it, since both grow with the project (`BE-PAYLOAD-001`).
- **A part record** carries its path, its project file's path, `state` (`measured` or `unreadable`), `bytes` when measured, and `linked`. When staged it also carries `head-bytes` and `refused`, as a project file does (`measure_project_files`, `head_bytes`). `examined` counts measured parts.
- **A part over the threshold** joins `oversized` with a new `ArtifactKind`, `project-part`. Its one fix, a new `FixKind`, is splitting it into sibling parts, each named by its index (spec, *Parts*). Its `message` is the `artifact-size` finding message (`finding_message`), so a stored waiver covers it by the decided rule (`decide`). An `unreadable` part goes to `skipped` under `artifact-unreadable`.
- **Staged.** The part set is the entries directly under each parts directory in the index the pending commit records (`ProjectRepository::staged_index`, spec 018), named through `ProjectRepository::discover` with `to_git` (spec 059). A part deleted in the commit is therefore absent and passes, and its index link becomes the `missing-part` finding of the next unstaged call (AC5; spec, Edge Cases). `part-findings` is absent under `staged`, not empty: the hook refuses on size alone (spec, Resolved Questions), and absent says the list was not computed.
- **`refused` and `refused-count`.** Staged only, `refused` lists the path of each refused project file and part, bounded with the other lists, and `refused-count` is its count, inline in both forms, which the CLI's exit reads. A count with no list of its own would have to be an `IRREGULAR_COUNTS` entry, which the shared test helper holds present in every file-form result, a feature-only one included (the agent's recommendation, adopted by the operator, 2026-11-25). `main.rs` names each refused project file and part, and each unmeasurable subject, on stderr from the result before it is bounded (`check_artifact_size::whole`), as it names a broken link from `check-corpus-links`' whole scan, so it reads no lists file. The shipped hook's call, `check-artifact-size --project-files --staged`, is unchanged.
- **A feature-only call** carries none of this, so `/clarify` and `/plan`'s step 8 get the same bytes as before.

### `/plan` and `/analyze` read every part before judging the plan (AC1, AC2)

**`/plan`.**

- In `framework/reference/plan.md` §Cross-spec context checklist, *Always read* becomes `system.md` plus every part listed under it by `check-artifact-size` invoked with `project-files` and no feature. `events.md` and `errors.md` are read with their parts under their existing conditions. The run names the parts it read.
- `framework/commands/plan.md`'s Scope Boundaries names the parts beside `specs/system.md`.
- In `framework/reference/plan.md`, §Create the plan step 3 and §Validation gate's *Plan does not conflict with `system.md`* cover the file and its parts. An `unreadable` part is reported in the gate prompt as unexamined, never as no conflict.
- The call is host prose, not a numbered step. The judgment it feeds is host work, which the exec walker no-ops (`framework/commands/plan.md`, **Exec-path scope**), so a backticked dispatch would buy nothing.

**`/analyze`.**

- Step 15 judges *the plan does not contradict `system.md`*. Before that judgment it invokes `check-artifact-size` with `project-files` and no feature, and reads every part the result lists under `system.md`, the parts the judgment is against (the agent's recommendation, adopted by the operator, 2026-11-25). Step 17's call is unchanged.
- Step 15 already carries `audit:ignore-promotion` (the marker above it in `framework/commands/analyze.md`). Under `ductus exec` it records `integrity-not-checked` as before (`framework/reference/analyze.md` §Unexamined targets (informational)).
- An `unreadable` part is not judged against. In `framework/reference/analyze.md`, §Plan consistency (blocking if plan exists), *How each runs*, records the judgment unexamined for that part, under `artifact-unreadable`. Step 17's skip of the same part already records that reason, so the part is counted once and no reason joins the closed set.
- `framework/commands/analyze.md`'s Scope Boundaries names the parts beside the three files.

### `/implement` and `/review` read by pointer (AC3)

`framework/reference/implement.md` step 4 says to follow conventions in `AGENTS.md` and `specs/system.md`. `framework/reference/review.md` says to cross-reference `specs/system.md`. Each adds two things: the parts those files' pointers name for the work in hand, and that the run says which parts it read. Neither command calls a primitive, because the pointer says when to read a part (spec, Resolved Questions, *Does a command read every part*).

### `/analyze` records the integrity findings (AC6, AC12, AC20)

- Step 17 records each `part-findings` entry as an Advisory finding, family `project-parts`, with its `message` and `path`. `framework/reference/analyze.md` §Artifact size (advisory) states them.
- `write-analysis` refuses only an empty family (`write_analysis.rs`, the finding validation), so no closed set changes.
- Under `ductus exec`, the tally's `check-artifact-size` arm (`runtime/src/interpreter/analyze_tally.rs`) adds `part-findings-count` to the advisory tier, as it adds `oversized`. That module is 022's runtime core: 022's spec says it owns `analyze_tally.rs`, in its signpost on 067.
- Advisory findings never hold `done` (spec 058).

### `prune-project` walks parts and moves a pointer's target (AC7, AC13, AC14)

- **Subjects.** The four project files come first, then each `measured` part from `project_parts`. Each part is segmented by its project file's grammar (041's data model, §`prune-project`, Segmentation), so a part of `events.md` carries catalog identifiers and joins the literal search, while every part, like each project file, is left out of the search's sources, so an entry is never a hit on its own file. `files` stays the four project files. Each part gets the same record, with `part-of` naming its project file, in a new list, `part-files`. `check_args` accepts a part's path for `remove` and `replace`. The result carries `part-findings` for the preview to show, and `parts-unlisted`, each directory under `.ductus/docs/` that could not be listed, so its parts read as unknown, never none (the agent's recommendation, adopted by the operator, 2026-11-25).
- **Bound.** `part-files`, `part-findings`, `parts-unlisted`, `move-candidates` and a move's referrers each grow with the project. They join `entries` among the lists moved to `lists-file` past the read size, each with its count inline (041's data model §`prune-project`, `form`; `BE-PAYLOAD-001`).
- **Routing** (host; `framework/commands/prune.md`, *Project files*). An architecture entry goes to `system.md` or to the part it belongs in. A procedure leaving `AGENTS.md` goes to a part under `.ductus/docs/agents/`, a README beside the code, or a named skill. The host writes a new part before the apply, as it writes any home.
- **Candidates.** A preview lists `move-candidates`: each distinct markdown target inside the project that exists, that a project file or part links to, outside every parts directory, the spec root and `.ductus/`, and other than `AGENTS.md`, with the files linking it. The host judges which target is a part (spec, Resolved Questions, *How do existing pointers move*).
- **Walk order.** The move proposals come before the entry walk, and the operator may end the run after them. The report then names each entry left unjudged as not examined, never as kept.
- **Search.** A preview passing `move: {from, to}` runs the literal search for `from`'s project-relative path. A call names one move, so each move's search reads the tree the last one left. `from` must be a `move-candidates` path, and `to` a new `*.md` path directly under a parts directory. The search covers every file the project's repository tracks, the spec root included, except `from` itself (`tracked_project_paths`). That scope differs from the catalog search's, which leaves out the spec root (`search` in `prune_project.rs`); here the spec root holds 69 of the 81 referrers. A file that is, or lies under, a link leaving the project is named and not read, as the catalog search names one. A match needs a boundary on each side (the agent's recommendation, adopted by the operator, 2026-11-26). Before the path, once a run of `./` and `../` segments and a root `/` are set aside, no path character joins it, so a longer path ending in it does not match. After it, no path character follows, and a `.` followed by one is a longer name, so a longer path starting with it does not match either. One function finds the occurrences a preview counts and an apply rewrites. The result lists each referrer with its occurrence count.
- **Apply.** An apply passes the same `move` with the referrers the operator confirmed, and lists nothing else: the move rewrites project files, whose entries the walk previews afresh. A confirmed referrer the search would not find refuses the whole apply before anything is written, as a stale entry does. A found one left out is kept, so a decision record keeps the old name (§drift-prevention, the sweep rule). Under one hold of the compare-and-set lock, the apply reads `from`, `to` and each confirmed referrer again and compares each with its read (the agent's recommendation, adopted by the operator, 2026-11-26). When any changed, it writes nothing and names each. Otherwise it:
  - writes `to` create-only (`write_new_atomic`), with the moved file's own relative links rewritten for its new directory, which §drift-prevention's *No dead references in live artifacts* requires in the same change;
  - rewrites each confirmed referrer's occurrences to `to`'s path, keeping the prefix before each, so `../../docs/x.md` becomes `../../.ductus/docs/agents/x.md`;
  - removes `from`.

  So a move is whole or absent among the writers that go through the guard, and a refusal leaves no referrer naming a file that is gone. The hold is one re-read and one write per file the move names (041's data model, *The write guard*; 022's plan, *Compare before persist*).
- **Scope.** Writing referrers outside the four project files widens `--project`'s writes, as 075 widened them for homes, and `framework/commands/prune.md`'s Scope Boundaries says so.
- **Containment** (`BE-INPUT-004`). `from` must be a `move-candidates` path, and `candidates` keeps a link only when `leaves_project` is false; `check` passes `to` through `validate_contained` before anything is read; `search` passes each tracked file through `validate_contained` and names one leaving the project in `outside-project`, never read; and the commit re-checks each path it reads, writes or removes with `validate_contained` under the lock (`runtime/src/primitives/prune_project/moves.rs`; `commit_if_unchanged` in `runtime/src/primitives/mod.rs`). So neither path, nor a referrer, resolves through a symbolic link out of the project (the agent's recommendation, adopted by the operator, 2026-11-26).

### An absent parts directory is no orphaned reference (AC22)

- **The exemption.** In `check-orphaned-references`' scan (`compute` in `runtime/src/primitives/check_orphaned_references.rs`), an absent target whose path, its trailing `/` trimmed, is a project file's parts directory is no finding. The test is `kind_of_dir` in `runtime/src/primitives/project_parts.rs`, over `KINDS` and `parts_dir`, the one test of a directory against them that `part_of` and the stray-directory finding read too, so it is the four directories `check-artifact-size` measures and cannot drift from them. A file under one is still a finding, and so is a directory under `.ductus/docs/` that is no project file's parts directory.
- **Why.** The `ductus:memory-routing` block (AC19) names `.ductus/docs/agents/`, and `/ductus` rewrites that block in every adopter's `AGENTS.md` on every run (`framework/bootstrap/ductus.md` §Shared Files, **Memory routing**: "The block is written on every run"), while a parts directory exists only once a part does (spec, Edge Cases). Every adopter without parts got the finding on every `/analyze` run, with no edit that could clear it (an adopter's report against 0.65.1, 2026-11-30).
- **Not the suppression list 027 rules out.** 027's `migration-chain-reference-integrity` and 067's `orphaned-reference-check` report a legitimately absent optional path, because a list of such paths would be an input an author must remember to keep. This set is no such list: 087 defines what an absent parts directory means, and the runtime's one enumeration of them supplies it. Both scenarios' edge cases name the exception.
- **Silent, as the other exemptions are.** It is not recorded in `skipped`, since it excludes by construction (067's `orphan-check-skips-ignored-local-state`).
- **Rejected: not reading text inside ductus-managed blocks.** It needs a parser for every `<!-- BEGIN ductus:… -->` region, which `merge-managed-block`'s matcher is not, since it finds one named marker (`merge_html_comment` in `runtime/src/primitives/merge_managed_block.rs`), and a rule for an unbalanced marker. It leaves every path a block names unchecked in adopters, and no framework-side check covers a backticked path in a block (026's scenario `family-35-manifest-destination-links` resolves relative links). A test replacing it would still need this exemption, since no manifest row installs `.ductus/docs/agents/` (`grep -n '.ductus/docs' framework/bootstrap/ductus.md` finds only the `read-size-bytes` comment and the memory-routing line, 2026-11-30) (the agent's recommendation, adopted by the operator, 2026-11-30).

### The migration entry announces the move (AC15)

- **Entry.** The procedure is `framework/migrations/report-project-file-links-into-docs.md`, registered in `framework/migrations.toml` at `introduced_in` 0.65.0, the release after the `ductus-v0.64.0` tag that `version` named when the entry was registered. Pending entries are those after `last_applied` by `introduced_in`, then `id` (`framework/bootstrap/ductus-procedure.md`, Pre-run Migrations), so the id sorts after `project-review-record`, 084's entry at 0.65.0, and a `--ref=main` adopter whose `last_applied` is that entry still runs this one (audit 10d; the agent's recommendation, adopted by the operator, 2026-11-26).
- **Seed.** The `claude` row's `settings_template` seeds `Bash(.ductus/bin/ductus prune-project *)` and its `.exe` twin, as it seeds `label-criteria` and `relocate-audit-records` (the registry's `claude` row in `framework/bootstrap/ductus.md`), so a Manual-mode bootstrap applying the entry does not prompt. `install.sh`'s copy of the seed carries it too, as `framework/bootstrap/govern.md` did until 049's AC14 made it a stub (the agent's recommendation, adopted by the operator, 2026-11-26).
- **Procedure.** It runs `prune-project` as a preview, through the CLI at the pointer path that Pre-flight brought to the pinned version. It does not use the session's MCP server, which in an upgrade can be an older binary (`framework/bootstrap/ductus.md`, the agent-runtimes note: MCP when registered, otherwise the CLI). It reports each `move-candidates` target under `docs/`, with the project file linking it and `/{project}:prune --project`, and writes nothing. With no such target it reports nothing. A result without `move-candidates` is reported as not checked, naming the command, never as no link.
- **One list.** The same list serves AC14 and AC15.
- **Installer change.** Its task therefore includes a scratch-adopter bootstrap run (`AGENTS.md`'s rule; **§Exercising an installer change without a push** in `.ductus/docs/agents/developing-ductus.md`).
- **Not an impact on 027.** The entry changes none of 027's contract. 087 declares 027 in `cross-spec-impact:` for the orphaned-reference exemption alone (*An absent parts directory is no orphaned reference*, above).

### A shared constitution's parts (AC16, AC17)

- **Measured.** `resolve-constitutions`' measured entry lists every `loaded` record's parts in one top-level `parts` list, with `parts-count` inline in both forms, so the bounding, the exec walker's restore and its test helper read it as they read every bounded list (the agent's recommendation, adopted by the operator, 2026-11-26). Each part carries its record's `alias`, its `path`, `bytes`, `over-limit` and `warning`, measured as the document is (`measure` and `over_limit_warning` in `runtime/src/primitives/resolve_constitutions.rs`). A part that cannot be opened, and a directory that cannot be listed, carry no `bytes` and read as not measured.
- **Skipped.** A `skipped` record carries no parts, and `/target` step 4 reports its parts as not measured along with it.
- **Unmeasured callers.** The unmeasured function, which `write-review` and `write-analysis` call (`resolve_constitutions::run` in `runtime/src/primitives/write_review.rs` and `write_analysis.rs`) and `/ductus` invokes with `unmeasured: true` (`framework/bootstrap/ductus.md`), reads no part. So neither record nor the imports block changes, and `/analyze` records no part finding (AC17).
- **Bound.** The parts lists are bounded as `check-artifact-size`'s are, because a checkout's directory sets their length, not the project's registry (`BE-PAYLOAD-001`). This changes 055's data model, **Bound**.
- **Departure.** 055's `BE-INPUT-004` departure reason adds the fixed `.ductus/docs/constitution/` beside `constitution.md`.

### Text surfaces (AC9, AC13, AC19)

- **Constitution.** Four edits:
  - §spec-phase's tree gains a `.ductus/docs/{file}/` line naming an index's parts;
  - §drift-prevention's routing sends a procedure to `.ductus/docs/agents/`;
  - *No dead references* names project files and their parts among the live artifacts;
  - the canonical-sources table gains a row for a project file split into an index and parts.

  The drafted additions measure 240 bytes (`wc -c` of the drafted strings, 2026-11-24). The headroom is 481 bytes: `framework/constitution.md` is 49,519 bytes at `b9d75c27` (`wc -c`) against the 50,000-byte ceiling in `scripts/lint-governing-size.sh`. The task re-measures, and cuts a restatement in the same commit if another change has taken the headroom.
- **Routing.** 075's routing-table row *A procedure for one kind of task* names `.ductus/docs/agents/` in place of `docs/`, and so does `framework/bootstrap/ductus.md`'s `ductus:memory-routing` line. The line was copied to `framework/bootstrap/govern.md` while audit Family 21 held it byte-identical; since 049's AC14 it is a stub. Every adopter receives it on its next `/ductus`.
- **Configuration text.** The `[artifacts]` entry in `docs/configuration.md` and the commented schema in `framework/bootstrap/ductus.md` §Project Configuration say `read-size-bytes` limits parts too. This keeps 075's AC16 claim true.

### This repository's procedure file moves

`docs/developing-ductus.md` → `.ductus/docs/agents/developing-ductus.md`, in 087's last task, by running `/ductus:prune --project` here (the agent's recommendation, adopted by the operator, 2026-11-24).

- **Why in 087.** A real tree proves AC14's move before `done`, so a defect it finds lands in this spec. The tree holds 98 occurrences in 81 tracked files (`git grep -l` and `-c`, 2026-11-24): 69 specs, 7 scripts, 2 `runtime/src`, 1 workflow, `README.md` and `AGENTS.md`.
- **The run is the move.** The walk stops after the move proposal (*Walk order*, above). Judging the rest of `AGENTS.md`'s entries is not part of this task.
- **Records.** Every referrer is confirmed, this spec's own files included, so the citations of the procedure's headings follow the file. The substitution turns a line recording the move into `X → X`, and a recorded measurement into a claim about the new path. The next commit restores each such line to the old path in the `` ` → ` `` form, or rewords it into non-path form. Body path existence exempts that form, so it does not read such a line as a dead path (`framework/reference/analyze.md`).
- **Commit shape.** The rename and the referrer substitution land in one commit, apart from every other edit, so that each spec it touches reads it as a mechanical sweep (§drift-prevention). The sweep-targets edit and the record restoration follow in a commit of their own.
- **Sweep targets.** `AGENTS.md`'s sweep-targets list gains `.ductus/docs/` (spec, *Sweeping*).
- **`AGENTS.md` size.** The file names the path 4 times (`git grep -c`, 2026-11-24). Each rewrite adds 15 bytes and the sweep-targets entry adds 17, so the file grows by 77 bytes against its 50,000-byte ceiling (`scripts/lint-governing-size.sh`). It measured 49,427 bytes (`wc -c` of the working tree, 2026-11-24), a figure that includes another session's uncommitted edits. The task re-measures before committing.

### Every registry layout (AC18)

No primitive is added and no tool is renamed, so neither layout's MCP allow list changes. The `claude` row's bootstrap seed gains `prune-project` for the migration entry, and `pi` has no permission surface to seed (its registry row's empty `settings_template` in `framework/bootstrap/ductus.md`). Each layout takes the command changes through its generated copies: `.claude/commands/ductus/*.md` for `claude-style` and `.pi/prompts/ductus-*.md` for `pi`, which the hook regenerates (`scripts/gen-claude-commands.sh`, run by `.githooks/pre-commit`). Each commit that ships a command or runtime surface records both layouts' impact in its message.

### No regression without parts (AC8)

"The same results" means four things:

- A feature-only call's JSON is byte-identical.
- A `project-files` call keeps every earlier key and value, with `parts` and `part-findings` empty and their counts 0. They are present, not absent, so an unstaged call's empty list never reads like a staged call's uncomputed one.
- `prune-project` keeps every earlier key and value, with its new lists empty.
- The read scope adds no file.

A fixture of four project files with no `.ductus/docs/` asserts each.

**`BE-COMPAT-001`**, within major version zero (`version` read 0.64.0 at the decision; the agent's recommendation, adopted by the operator, 2026-11-26). Breaking: `check-artifact-size`'s `oversized[].kind` gains `project-part` and its fixes' `kind` gains `split-part`, response enums whose doc comments in `runtime/src/schema/primitives.rs` (`ArtifactKind`, `FixKind`) do not document them as open; and a staged call now exits non-zero on a refused part, so a commit that passed can be refused. Additive: `check-artifact-size`'s `parts`, `part-findings`, `parts-count`, `part-findings-count` and staged `refused-count`, each part's `head-bytes` and `refused`, and `skipped` entries for unreadable parts, unlisted parts directories and non-markdown links leaving the project; `prune-project`'s optional `move` argument, a file record's `part-of`, its `part-files`, `part-findings`, `parts-unlisted`, `move-candidates`, `move-search`, `move-referrers` and `stale-referrers` with their counts, `entries` holding each part's, and a part's path accepted where a project file's is; `resolve-constitutions`' `parts` and `parts-count`, with `form` and `lists-file` when a threshold is reported. No field is removed, renamed or retyped (`git diff 41d996f4` of `runtime/src/schema/primitives.rs` removes no `pub` field).

### Tests fail without their behavior (AC10)

Each test is proven to fail with its behavior removed (`QUAL-TEST-001`; **§Proving a test fails** in `.ductus/docs/agents/developing-ductus.md`). The task that adds a test records the proof in its commit.

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `runtime/src/primitives/project_parts.rs` | Create | The part set, linkage and integrity findings |
| `runtime/src/primitives/mod.rs` | Modify | Declare the module |
| `runtime/src/primitives/check_corpus_links.rs` | Modify | Link scanner helpers made `pub(crate)` |
| `runtime/src/primitives/check_artifact_size.rs` | Modify | Parts, `part-findings`, `refused-count`, staged parts |
| `runtime/src/primitives/prune_project.rs` | Modify | Parts as subjects, `move-candidates`, `move` |
| `runtime/src/primitives/prune_project/moves.rs` | Create | The move's candidates, search and apply |
| `runtime/src/primitives/guarded.rs` | Modify | The raw-writes allowlist counts the multi-file commit's rename |
| `runtime/src/session.rs` | Modify | The compare-and-set lock's hold bound |
| `specs/022-deterministic-runtime/plan.md` | Modify | The compare-and-set guard's hold bound |
| `runtime/src/primitives/resolve_constitutions.rs` | Modify | A loaded constitution's parts |
| `runtime/src/schema/primitives.rs` | Modify | New fields, kinds and arguments |
| `runtime/src/schema/descriptions.rs` | Modify | The four primitives' descriptions |
| `runtime/src/primitives/check_orphaned_references.rs` | Modify | An absent parts directory named itself is no finding |
| `runtime/CHANGELOG.md` | Modify | The orphaned-reference fix |
| `runtime/src/main.rs` | Modify | Staged stderr for a refused part; `move` on the CLI |
| `runtime/src/interpreter/analyze_tally.rs` | Modify | Count `part-findings` as advisory |
| `runtime/tests/check_artifact_size_cli.rs` | Modify | A refused part's exit and stderr |
| `runtime/tests/size_hook.rs` | Create | The shipped hook refuses a grown part |
| `runtime/tests/result_sizes.rs` | Modify | Measured cases for the new lists |
| `framework/commands/plan.md` | Modify | Scope names the parts |
| `framework/reference/plan.md` | Modify | Checklist, create-the-plan and gate read parts |
| `framework/commands/analyze.md` | Modify | Scope; step 15 reads parts; step 17 records findings |
| `framework/reference/analyze.md` | Modify | Plan consistency, artifact-size and orphaned-reference sections |
| `framework/reference/implement.md` | Modify | Read the parts a pointer names |
| `framework/reference/review.md` | Modify | Read the parts a pointer names |
| `framework/commands/prune.md` | Modify | Parts, routing, the move, scope |
| `framework/commands/target.md` | Modify | Step 4 reports a constitution's parts |
| `framework/constitution.md` | Modify | Tree, routing, live artifacts, canonical source |
| `framework/bootstrap/ductus.md` | Modify | Memory-routing line; `read-size-bytes` comment; the `prune-project` seed |
| `install.sh` | Modify | Its copy of the `claude` seed |
| `framework/migrations.toml` | Modify | Register the entry |
| `framework/migrations/report-project-file-links-into-docs.md` | Create | Report project-file links into `docs/` |
| `README.md` | Modify | The moved file's path |
| `docs/configuration.md` | Modify | `[artifacts]` limits parts |
| `.ductus/docs/agents/developing-ductus.md` | Create | This repository's procedure part: `docs/developing-ductus.md` → `.ductus/docs/agents/developing-ductus.md` |
| `AGENTS.md` | Modify | Pointer to the part; sweep targets |
| `.github/workflows/framework-checks.yml` | Modify | The moved file's path |
| `runtime/src/parser/mod.rs` | Modify | The moved file's path |
| `runtime/src/primitives/check_owed_work.rs` | Modify | The moved file's path |
| `scripts/analyze/check.py` | Modify | The moved file's path |
| `scripts/analyze/combine.py` | Modify | The moved file's path |
| `scripts/mutation/exec-arguments.py` | Modify | The moved file's path |
| `scripts/mutation/run.py` | Modify | The moved file's path |
| `scripts/mutation/stderr-warnings-022.py` | Modify | The moved file's path |
| `scripts/stale-literals.sh` | Modify | The moved file's path |
| `scripts/tests/test-stale-literals.sh` | Modify | The moved file's path |
| `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md` | Modify | Parts in the result |
| `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md` | Modify | `/plan`'s read call |
| `specs/063-oversized-artifacts-warn-with-a-fix/spec.md` | Modify | Signpost |
| `specs/041-task-pruning/data-model.md` | Modify | Parts as subjects; the move |
| `specs/041-task-pruning/spec.md` | Modify | Signpost |
| `specs/041-task-pruning/plan.md` | Modify | A procedure's home in the host judgment |
| `specs/041-task-pruning/scenarios/prune-walks-the-project-files.md` | Modify | A procedure's home in the walk |
| `docs/slash-commands.md` | Modify | `/prune --project`'s move |
| `specs/055-shared-constitution/data-model.md` | Modify | A loaded record's parts; bound |
| `specs/055-shared-constitution/spec.md` | Modify | Signpost; departure reason |
| `specs/050-constitution/spec.md` | Modify | Signpost |
| `specs/075-agents-md-holds-what-every-session-needs/spec.md` | Modify | Routing row; signpost |
| `specs/022-deterministic-runtime/spec.md` | Modify | Signpost |
| `specs/067-analyze-and-audit-checks/data-model.md` | Modify | `plan-consistency` judges the parts too; what `check-orphaned-references` never reports |
| `specs/067-analyze-and-audit-checks/spec.md` | Modify | Signpost |
| `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md` | Modify | The parts-directory exception |
| `specs/027-bootstrap-migration-registry/scenarios/migration-chain-reference-integrity.md` | Modify | The parts-directory exception |
| `specs/027-bootstrap-migration-registry/spec.md` | Modify | Signpost |
| `runtime/src/schema/paths.rs` | Modify | The `.ductus` directory constant |
| `runtime/src/interpreter/mod.rs` | Modify | Exec `/analyze` tests: an unlinked part counted, a shared constitution's part not |
| `framework/bootstrap/hooks/ductus-pre-commit` | Modify | Step 4 refuses a grown part |
| `framework/bootstrap/ductus-procedure.md` | Modify | The hook's description names the part refusal |
| `docs/analyze.md` | Modify | The Artifact size row names the parts; the Project parts row |
| `scripts/analyze/split.py` | Modify | Step 15's subjects take the measured parts |
| `scripts/analyze/briefs.py` | Modify | Step 15's brief names the parts |
| `scripts/analyze/step15-brief.md` | Modify | The plan is judged against the file and its parts |
| `scripts/analyze/record.py` | Modify | An Advisory `project-parts` finding per `part-findings` entry |
| `scripts/analyze/detect.py` | Modify | The size summary shows `part-findings` |
| `scripts/tests/test-analyze-scripts.py` | Modify | Task 13's cases |
| `scripts/mutation/project-parts-087.py` | Create | 087's mutants |
| `scripts/mutation/artifact-size-bounded.py` | Modify | A docstring and an anchor follow `report_refused_sizes` |
| `scripts/mutation/compare-and-set-041.py` | Modify | Anchors moved by the apply's refactor |
| `scripts/mutation/prune-project.py` | Modify | Anchors moved by the walk's refactor |
| `scripts/mutation/prune-project-containment.py` | Modify | Anchors moved by the move |
| `scripts/mutation/resolve-constitutions-size.py` | Modify | Anchors moved by the parts measure |
| `scripts/mutation/owner-reviews-067.py` | Modify | An anchor re-pointed at the shared helper |

The 69 spec files that name the procedure file's old path are re-pointed by the move too.

## Data Model

This spec adds no `data-model.md`, because each shape belongs to its primitive's owner, as 075 decided (075's plan, *Data Model*). Each owner's data model changes in the task that changes the primitive:

- 063's `data-model.md` gains `parts`, `part-findings`, `refused-count`, `project-part` and its fix.
- 041's gains parts as subjects, `move-candidates` and `move`.
- 055's gains a loaded record's `parts` and their bound.
- 067's names a parts directory among what `check-orphaned-references` never reports.

## Trade-offs

- **Rejected: a new primitive listing parts.** It needs seven registration sites (**§Adding or removing a runtime primitive** in `.ductus/docs/agents/developing-ductus.md`), an allow entry per registry layout, and an entry in two commands' `ToolSearch` lines. It would be a second tool serving a list `check-artifact-size` must produce anyway, for AC4–AC6.
- **Rejected: renumbering `/analyze` so step 17's call precedes step 15.** Up to 54 files cite those step numbers (`git grep -l -E 'step 1[5-9]|step 2[0-2]|steps? 1[5-9]'` over `framework/`, `runtime/`, `scripts/`, `docs/` and `specs/`, 2026-11-24; an upper bound, since the pattern also matches other commands' steps). Reading step 17's result in step 15 would reverse the walk's order. The chosen route costs one more call per interactive `/analyze`, whose result over this repository the spec's *Cost* section measures.
- **Rejected: nesting parts inside each `project-files` record.** It makes the four-record list unbounded, and the staged CLI reads that list inline (`report_refused_sizes` in `runtime/src/main.rs` reads the result before it is bounded, `check_artifact_size::whole`).
- **Rejected: the host moving the file and editing each referrer.** Here that is 98 occurrences in 81 files, and a mechanical rewrite is runtime-eligible (§runtime-boundary, *Eligibility criteria*).
- **Rejected: a search that also resolves links written relative to another directory.** The spec names a literal search (*Moving what exists*). Such a link — `docs/b.md` linking `x.md` — is not found, and the preview says the search was literal, as the catalog search does.
- **Rejected: a migration that parses links itself.** That is a second parse of the list `prune-project` already returns. Its cost is the preview's catalog search, run once per repository.
- **Rejected: scenarios on the owning specs, the route 075 took.** It reopens six specs that were `done` when this was decided (022, 041, 050, 055, 063 and 075, each `status: done` at `7d16922c`, the commit that first wrote this trade-off), each then owing a review and an analysis. It also moves the work out of the spec that requires it, against `AGENTS.md`'s shared-surface rule.
- **Limitations.**
  - Integrity findings are not computed under `staged`.
  - A nested file in a shared constitution's parts directory is not reported, since nothing here judges a checkout.

## Cross-spec impact

| Spec | What changes | Discharge |
| --- | --- | --- |
| 022 | Exec tally arm; link scanner made `pub(crate)`; the guard's multi-file commit under one lock hold | Signpost in its `spec.md`; its plan's hold bound |
| 027 | `migration-chain-reference-integrity`'s batch-end check leaves an absent parts directory unreported | Signpost; scenario edge case |
| 041 | `prune-project` parts, candidates and move; `/prune --project` text | Signpost; data model §`prune-project` |
| 050 | Constitution tree, routing, live artifacts, canonical sources | Signpost |
| 055 | `resolve-constitutions` parts; `/target` step 4; departure reason | Signpost; data model; departure reason |
| 063 | `check-artifact-size` parts and findings; `/analyze` steps 15 and 17 | Signpost; data model; scenario sentence |
| 067 | `plan-consistency`'s judgment of `system.md` covers its parts; `check-orphaned-references` leaves an absent parts directory unreported | Signpost; data-model sentences; scenario edge case |
| 075 | Routing-table row; memory-routing line | Row edit; signpost |

- **Signposts.** Each is a blockquote. A blockquote line induces no `dependencies:` edge (`derive-dependencies`), so no cycle forms. It adds no criterion or task, so each owner stays `done` (§spec-lifecycle).
- **Read scopes.** No spec's criterion or scenario states the read scopes 087 widens. A `git grep` of `specs/*/spec.md` and `specs/*/scenarios/*.md` for *Cross-spec context checklist*, *Always read* and *Plan does not contradict* finds only 071's kept-section marker, and that section stays.
- **067.** Its data model's `plan-consistency` entry states the judgment as "a contradiction of `system.md`", which this spec widens to the file and its parts. 067's AC7, the step that judges against `specs/system.md`, still holds.
- **Not impacted.** 071; and 081, since `.ductus/` is already among the artifacts. 027's contract is unchanged by the migration entry (see the migration decision); its impact is the orphaned-reference exemption.

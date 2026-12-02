---
description: The /ductus sections that run after the framework archive is extracted.
---

# ductus — archive half

The half of the `/ductus` procedure that cannot run before the framework archive
exists. It ships **in** that archive and is read from the extracted tree at
`{framework-root}/framework/bootstrap/ductus-procedure.md`, where
`{framework-root}` is the framework root **Archive fetch and extract** derives
from the extraction.

Three things follow, and each is the point of the split:

- **It is never installed.** `install.sh` does not place it, the `ductus`
  self-install step does not write it, and no manifest names it. What an adopter
  curls, installs into every agent, loads into context at every invocation, and
  byte-compares on every run is `framework/bootstrap/ductus.md` alone.
- **It is never stale.** There is no self-update check for this file and none is
  needed: it is re-fetched from the archive on every run, so an installed copy
  cannot fall behind it.
- **Nothing dispatches from here.** `## Instructions` in
  `framework/bootstrap/ductus.md` is the numbered walker for the whole run, and
  it stays installed. This file is reference prose the host reads when the run
  reaches these sections.

A run that halts in the pre-flight phase never reads this file — which is exactly
the set of sections **Pre-flight abort** already skips.

**Where a named section lives.** The reverse of the rule the installed half
states: a **bolded section name** below that has no heading in *this* file is in
`framework/bootstrap/ductus.md`, the half the adopter has installed —
**Pre-flight Phase**, **Derived values**, **Shared Files**, **Per-Agent
Scaffolding**, **Project Configuration**, **Collect Project Inputs**, **Archive
fetch and extract** and **Pre-flight abort** among them. That file is already
loaded whenever this one is read, because reaching this file means the run got
past the archive fetch. A `§name` is kept, as it is there, for a heading in this
file or a constitution marker, so `resolve-anchor` can check every one.

## Pre-run Migrations

Adopter-side cleanup for conventions that have been removed or renamed since the adopter's last `/ductus` run. Driven by a machine-readable registry at `framework/migrations.toml` (one `[[migrations]]` entry per active removal); per-entry procedure bodies live at `framework/migrations/{id}.md`. Spec [027 — Bootstrap Migration Registry](https://github.com/stonean/ductus/blob/main/specs/027-bootstrap-migration-registry/spec.md) defines the contract.

### Procedure

**Take the pre-run status first.** Before step 1, run `git status --porcelain -- specs/` (project-relative) and keep its output for the rest of the run. Nothing earlier in the run writes under `specs/`, so it is the tree as the adopter left it, and the **Frontmatter Migration**'s precheck judges it rather than a fresh status. When this section ends, whichever step ends it, run the same command again: each path that second output lists and the pre-run status does not is one this run's migrations made dirty, which **Post-Scaffolding Output** lists.

1. Read `framework/migrations.toml` from the fetched archive. If the file is missing or malformed (TOML parse error), abort with `Failed to read framework/migrations.toml; cannot run pre-run migrations.` and do not continue. Then apply the **Duplicate-id and reference-integrity guard** below, before any later step.
2. Resolve the **active config file** once for this run (write policy: **Project Configuration**) and read its `[migrations].last_applied` (treat an absent `[migrations]` section as null). Every marker write-back in step 7 targets this same resolved file, so the read and the write-backs agree even though the config file is itself a migration target; the steps that change the resolution mid-run are the two directory migrations: `govern-dir-consolidate`, whose config move makes `.govern/config.toml` the active file for every later step (its procedure file says so), and `ductus-rename`, whose step 2 moves that file to `.ductus/config.toml`, the active file from then on.
3. Filter the registry to entries where both:

   - `introduced_in` is greater than `last_applied`'s `introduced_in` (SemVer comparison, lex tie-break on `id`); when `last_applied` is null, every entry qualifies — unless the run is greenfield (step 4).
   - Either `sunset_after` is absent, or the current ductus release version is less than `sunset_after` (SemVer comparison).

4. If the run is **greenfield** — it began with no config file at any tier (`.ductus/config.toml`, `.govern/config.toml`, the root `.govern.toml`) **and** no spec-root directory, both observed at **Pre-flight Checks**, before **Collect Project Inputs** or **Recording the source** could create the config file — or a **first adoption**, which **Pre-flight Checks** decided from finding no signal an earlier `ductus` run leaves, skip the prompt and apply nothing: write `[migrations].last_applied = "{id}"` for the newest entry passing the `sunset_after` filter above (greatest `introduced_in`, the same `id` tie-break) to the active config file, as step 7 writes it, or write nothing when no entry passes it, as an empty registry writes no `last_applied`, emit nothing, and proceed to the next bootstrap section. Every migration converts something an earlier release left behind, and neither run holds any of it: a greenfield project holds nothing, and a first adoption's spec root and any root `constitution.md` are the project's own, which a migration would misread as legacy state (027's scenario `a-first-adoption-runs-no-migration`). Greenfield needs both absences, so a legacy adopter that has `specs/` but never wrote a config file is never read as greenfield, and its `{spec-root}/templates/spec.md` makes it an update, never a first adoption. Otherwise, if the filtered list is empty, emit nothing and proceed to the next bootstrap section.
5. Otherwise, prompt once with text of the form:

   ```text
   N framework migrations are pending since your last /ductus run:
     - {id} (introduced {introduced_in})
     ...
   Apply now? (Y/n)
   ```

6. On decline, emit `warning: N migrations skipped; pipeline commands may fail on legacy artifacts until applied. Re-run /ductus to apply.` and proceed without filesystem changes.
7. On confirm, for each filtered entry in order:

   1. Read `framework/migrations/{id}.md` from the fetched archive.
   2. Execute its `## Procedure` steps. The procedure file owns idempotency (step 1 of every procedure exits silently when the target artifact is absent), per-file user prompts (when applicable), and the post-scaffolding summary line.
   3. After the procedure completes successfully, update the active config file's `[migrations].last_applied = "{id}"` atomically (tempfile + rename, matching the rest of the config file's write semantics) — the file resolved at step 2, or, once a directory migration has moved it, the file that migration made active: `.govern/config.toml` after `govern-dir-consolidate`, `.ductus/config.toml` after `ductus-rename`. The update happens **per entry**, not at end of batch — an aborted batch resumes from the next-pending entry on the following `/ductus` run.
   4. If a procedure aborts (rare — only via explicit user "stop everything" path inside the procedure file), halt the loop. The retained `last_applied` value points at the last-completed entry; the next run resumes.

8. After the loop, invoke `check-orphaned-references` (MCP: `check-orphaned-references`) once and report each finding. Read `findings`, `examined` and `skipped` from the file its `lists-file` names when its `form` is `file`. Each migration is authored against the layout as it stood at its own `introduced_in` and is correct there; nothing validates the **composition**, and an adopter far enough behind runs several in one batch, so the composition is what they actually execute. A later entry moving a path an earlier entry wrote into an **adopter-owned** file — `create` strategy, so the manifest never overwrites it, and unpinned, so the pinned-invoker warning never fires — leaves a reference pointing at nothing, and nothing errors: a dangling import loads nothing, so the file it named is simply not in context, and a hook calling a moved generator fails at commit time, far from the run that broke it. Report `Orphaned reference: {referrer}:{line} names {target}, which does not exist; most likely orphaned by migration {id}` — the `{id}` clause is the host's to fill. The primitive reads `framework/migrations.toml` from the project tree, which an adopter does not have, so at this call site the result's `attribution` reads `watermark` and every finding's `migration` is empty. The host attributes each finding against the staging registry itself, `{framework-root}/framework/migrations.toml`: `{id}` is the newest entry, in step 3's ordering, with a `target_paths` value that equals the finding's `target` or is a directory or glob prefix of it, and the clause is dropped when no entry claims the path. Findings in `skipped` are referrers that could not be read; surface them as unexamined rather than folding them into a clean count. **The batch does not halt**: the migrations that applied are correct and re-running is safe, and the adopter may have hand-edited the reference, so this reports and never repairs. Run it on **every** batch, not only multi-entry ones — a single migration can orphan a reference just as a chain can, and scoping this to chains would make it run least often in the case it was written for. When the batch applied nothing, there is nothing to verify and nothing is emitted — not a clean bill of health for files it never examined. The same primitive is `/{project}:analyze`'s durable adopter-facing surface, where it runs without the registry; see [027 — Bootstrap Migration Registry](https://github.com/stonean/ductus/blob/main/specs/027-bootstrap-migration-registry/spec.md)'s `migration-chain-reference-integrity`.

### Stale-reference behavior

If the active config file's `[migrations].last_applied` references an `id` that no longer exists in the active registry (the entry was sunsetted since the adopter's last run), treat the field as "before the oldest active entry" and run every active entry. Emit one warning: `last_applied was "{retired_id}" which has been retired; see CHANGELOG.md for its recipe.` Adopters far enough behind to hit a sunsetted entry apply it manually from `CHANGELOG.md`.

### Duplicate-id and reference-integrity guard

If `framework/migrations.toml` contains two entries with the same `id`, or if any entry's `id` is not a slug (`^[a-z0-9]+(-[a-z0-9]+)*$`, lowercase letters and digits with single hyphens between) or its `procedure_file` is not exactly `framework/migrations/{id}.md`, or if an entry that passes that rule names a `procedure_file` that doesn't exist in the fetched archive, abort the loop before applying anything, with one line for each failure:

- `migration {id}: duplicate id in framework/migrations.toml` once for each `id` two or more entries share;
- `migration {id}: unsafe id or procedure_file` for an entry whose `id` or `procedure_file` fails the rule above. `extract-archive` skips links, so the staging tree holds none, and a slug's path stays under `framework/migrations/` by construction (`BE-INPUT-004`);
- `migration {id}: procedure file missing from archive` for an entry that passes the rule but whose `procedure_file` the archive lacks.

Test the rule before probing any `procedure_file`, and probe only an entry that passes it: an unsafe entry gets the unsafe line alone, and no registry value reaches the filesystem before it is contained, as Family 10's 10c contains a path before probing it. `last_applied` keeps its prior value, since nothing ran. `/audit`'s Family 10 (`scripts/audit/migration-coverage.sh`) catches a duplicate `id` (10f) and a missing procedure file (10c) at maintainer time, and the unsafe rule only in part, 10c for one refusing a `procedure_file` that resolves outside the repository; this guard is the runtime safety net.

## Frontmatter Migration

If `specs/` does not exist, skip this section — there is nothing to migrate.

Bring existing spec and scenario files into the YAML frontmatter format declared in `framework/constitution.md` §text-first-artifacts. Migration is idempotent: re-running on an already-migrated project produces no further metadata changes.

This section runs **after the Pre-flight Phase** so that a stale-ductus abort cannot leave migration changes from old rules on the working tree. The new ductus's migration logic — which may differ — is the only logic that ever writes migration changes.

### Precheck

Judge the **pre-run status** that **Pre-run Migrations** took before applying any entry, not a fresh `git status`. A file this run's migrations wrote is not in it, so it never makes the tree dirty; a file the adopter had changed is, whatever a migration did to it since. If it is non-empty, refuse with:

> Frontmatter Migration skipped: `specs/` had uncommitted changes before this run began ({paths}). Commit or stash them, then re-run `/ductus` to migrate. The rest of this run continues.

`{paths}` is the pre-run status's paths, project-relative and comma-separated (`git status --porcelain` prints them from the repository root, which a project in a subdirectory of its repository does not share). Write nothing in this section and continue with the next: the refusal stops the Frontmatter Migration, never the run, so the sections after it still replace what this run's migrations left half-upgraded, such as a hook calling scripts a migration deleted. Unrelated in-flight work outside `specs/` does not block migration.

### Walk

For each file matching one of:

- `specs/**/spec.md`
- `specs/**/scenarios/*.md`

Before reading a match, resolve the canonical paths of the project root, of `specs/` and of the match (`realpath`, which follows every symbolic link), and go on only when the canonical `specs/` lies under the canonical root and the match's canonical path lies under the canonical `specs/`, each compared by whole path components rather than as a string prefix. A match that fails either check, because it or a directory above it under `specs/` is a symbolic link pointing outside `specs/`, or because `specs/` itself is a link out of the project, is neither read nor written: skip it with reason "symbolic link leaving the spec root."

Determine whether the file needs migration:

- Read the first non-blank line of the file. If it is `---`, the file already has frontmatter — skip with reason "already frontmatter."
- Otherwise, scan the first few lines after the heading for bold-prefix metadata patterns (`**Status:**`, `**Dependencies:**`, `**spec-ref:**`). If at least one is found, the file needs migration.
- If no bold-prefix lines are present and no frontmatter exists, skip with reason "no metadata to migrate."

Skip files that appear in `.ductus/config.toml` `pinned.files` with reason "pinned." The adopter is responsible for migrating pinned files manually.

### Convert

For each file that needs migration:

**Spec files** (`spec.md`):

- Extract `**Status:** {value}` and `**Dependencies:** {value}` from the body.
- For dependencies, parse the comma-separated slug list. The literal value `none` becomes an empty list (`[]`).
- Preserve any additional bold-prefix fields the project may have added (e.g., `**Track:** lightweight` becomes `track: lightweight` under the open-schema rule).
- Construct the YAML frontmatter block:

  ```yaml
  ---
  status: {value}
  dependencies: [{slug, slug, ...}]
  ---
  ```

- Remove the bold-prefix lines from the body.
- Insert the frontmatter block at the very top of the file, with one blank line separating it from the heading.

**Scenario files** (`scenarios/{slug}.md`):

- Extract `**spec-ref:** {value}` from the body.
- Construct the YAML frontmatter block:

  ```yaml
  ---
  spec-ref: "{value}"
  ---
  ```

  Quote the `spec-ref` value because it conventionally contains an em-dash and spaces.

  **`spec-ref`, not `section`, is deliberate here — do not "correct" it.** A scenario's required field
  is `section` (§text-first-artifacts), and `spec-ref` is the legacy fallback the constitution keeps for
  pre-017 scenarios. A project still on bold-prefix metadata *is* pre-017, and its `**spec-ref:**` value
  names the parent feature *and* the section, which is what `spec-ref` means and is not what `section`
  means. Writing that value under `section` would rename the field while silently changing what it
  asserts; writing it under `spec-ref` is lossless, and every reader resolves it. The hard fail fires
  only when both keys are missing, so the migrated file is valid.

- Remove the bold-prefix line from the body.
- Insert the frontmatter block at the very top of the file, with one blank line separating it from the heading.

### Edge cases

- **Partially migrated file** (frontmatter present and bold-prefix lines also present in body): the walk above treats this as "already frontmatter" and skips. The user may run a manual cleanup pass; the migration does not attempt mixed-state recovery.
- **Malformed bold-prefix metadata** (e.g., missing `**Status:**` line, typo in field name, unparseable value): log a warning to the summary as `skipped (malformed metadata): {file path}` with a brief reason. The user repairs manually before re-running.
- **Bold-prefix metadata with custom fields**: preserved as additional frontmatter fields under the open-schema rule.
- **A match that leaves the spec root**: a `spec.md` or scenario reached through a symbolic link pointing outside `specs/`, or under a `specs/` that is itself a link out of the project, is skipped by the containment check in §Walk, so the migration never rewrites a file outside `specs/`.

### Summary

Print a per-file summary at the end of the migration step:

- `migrated: {file path}` for converted files
- `skipped (already frontmatter): {file path}` for files that were already in the new format
- `skipped (pinned): {file path}` for files listed in `.ductus/config.toml`
- `skipped (no metadata to migrate): {file path}` for files without recognizable metadata
- `skipped (malformed metadata): {file path} — {reason}` for files that could not be parsed
- `skipped (symbolic link leaving the spec root): {file path}` for files whose canonical path lies outside `specs/`

The user reviews the result via `git diff` and commits or aborts via `git restore`. No backup directory is created — git is the recovery mechanism.

## Security Audit (brownfield)

Run a one-time security audit when the project newly receives a security rule file alongside existing feature specs. This is the brownfield-adoption hook described in `specs/008-security-rules/spec.md` — it reports each gap with the spec it belongs to and **writes nothing**, so the adopter sees every gap at adoption, and each one resurfaces as a finding to disposition when `/{project}:analyze` next runs on its spec, rather than every legacy spec failing at once.

### Trigger

Run the audit only when **both** conditions hold after the **Shared Files** manifest pass has completed:

1. At least one of `specs/rules/security-backend.md`, `specs/rules/security-frontend.md` or `specs/rules/security-cross.md` was **newly created** by the manifest pass (the destination file did not exist before this run). A file that was merely updated or unchanged does not trigger the audit.
2. The project contains at least one feature spec directory under `specs/`, in either of the two forms `.ductus/constitution.md` §numbering defines — sequential (`000-skeleton`) or branch-scoped (`1234.1-retry-budget`). Do **not** re-derive the digit convention here: §numbering states that one membership rule recognizes both forms and that a surface reading the spec corpus calls it rather than restating it, because a second copy is how the two forms drift apart. An earlier wording of this step said "zero-padded, three-digit prefix", which excluded every branch-scoped directory and, past 999, sequential ones too.

If either condition fails, skip this section silently — no output, no finding. This covers the two routine cases:

- **Greenfield adoption** — no feature spec directories exist under `specs/`, so the audit has nothing to scan against.
- **Routine re-run** — the rule files were created on a prior run; the manifest pass reports them as "updated" or "unchanged" rather than "created".

### Loading rule files

For each rule file that passed the trigger:

1. Read the file from its destination path (`specs/rules/security-backend.md`, `specs/rules/security-frontend.md` or `specs/rules/security-cross.md`).
2. Apply the rule-file integrity checks `.ductus/reference/analyze.md` §Rules (blocking and advisory) applies to each loaded file: well-formed level-3 headings of the form `### {ID}`, the two required body fields (Statement, Verification), an ID matching the format `/{project}:analyze` reads for that file (`.ductus/reference/analyze.md`, "Which ID format governs a file"), and no duplicate IDs within the file. A `Rationale` or `Source` paragraph is **not** checked: constitution §rules requires neither, so requiring one would make a file that omits it unloadable.
3. If a file fails any integrity check, report `Security audit: {path} failed to load — {reason}; skipping audit for this file.` and continue with the other rule files (if applicable). Do not abort the surrounding `ductus` run.

This mirrors `/{project}:analyze`'s posture — partial or guessed-at parsing produces unreliable findings, so an unloadable file is treated as absent for audit purposes.

### Per-rule check

Apply each rule that loaded from a security rule file to each feature spec as `/{project}:analyze`'s per-rule assessment applies a loaded rule, which assesses it once per spec, and preview the finding that assessment would report:

1. Identify the specs in scope: each feature spec directory in the spec root (both forms, per the trigger above), its `spec.md`, `plan.md`, `data-model.md` and any `scenarios/*.md` read together, with each cross-spec file `/{project}:analyze`'s Scope Boundaries read, such as `specs/system.md`, `specs/errors.md` or a dependency spec, that the spec or a rule's Verification refers to, read for the commitments and facts it holds, a commitment the spec takes by reference included, not as a spec of its own.
2. Read the rule's whole **Verification** field: its trigger — what makes the rule applicable to a spec — the commitment a triggered spec must include, the cases it flags, and what it sets aside — a part of its commitment or a case — whether it names an owner or not, in its **Not flagged:** clause or elsewhere.
3. For each spec the rule's trigger fires against, produce one finding when the spec does not include the commitment or holds a case the rule flags, unless the rule sets that gap — the missing part of its commitment, or the flagged case — aside or names it as another rule's. Judge a load condition on such a yield ("where `security-backend.md` is also loaded") against the rule files under `specs/rules/` once the manifest pass has run — the set `/{project}:analyze` loads — not against the files this audit loaded, so a case yielded to a rule in an installed file is left to that rule, the owner `/{project}:analyze` reports it under. The finding names one artifact holding the gap: of `spec.md`, `plan.md`, `data-model.md` and the scenarios in filename order, the first holding a flagged case, else the first where the trigger fires, and never a cross-spec file.
4. A case a security rule names as a rule's in a file the manifest pass newly created, other than a security rule file, is previewed under that owner's ID, whether or not the spec includes the yielding rule's own commitment. Load the owner's file as **Loading rule files** loads a security rule file; its rules are applied only here. For each spec the yielding rule's trigger fires against and that holds the case, apply the owner to the case as item 3 applies a rule: a finding when the owner's trigger fires against the spec and the spec does not include the owner's commitment or holds the case in a form the owner flags and does not set aside, and none otherwise, as `/{project}:analyze` reports none. A part of the case the owner names as a further rule's is left to that rule, and previewed by this item only when that rule's file is a newly created file other than a security rule file; a part left to a rule in a security rule file is reported through item 3, or not at all. Only a spec that holds a case a security rule yields, or a part its owner passes on, draws an owner's line, whatever else the owner would find in another spec. A case left to a rule in a file installed before this run, or in a file that failed to load, is previewed by nothing: `/{project}:analyze` already applies the first, and the `failed to load` line names the second.
5. Report one finding per spec under each rule ID, however many rules or owners bring that rule its cases, as `/{project}:analyze` assesses each rule once per spec.

Rules whose Verification trigger does not fire against any spec produce no finding (the contextual-application property — silently inert when no spec exercises the rule's surface).

### Reporting findings

The audit writes no file. Each finding is reported as one line under the spec it belongs to:

```text
{Rule ID}: {affected artifact path} does not address — {one-line summary}
```

The `{one-line summary}` describes the gap concretely (e.g., `does not name a password hashing algorithm`, `does not specify an output encoding strategy`). Leading each line with the rule ID groups related findings and gives the adopter a stable handle for cross-referencing.

**Nothing is written to `specs/inbox.md`.** The inbox holds the todos a person logs, and no command writes a finding there, because it is the one destination no gate reads (`.ductus/constitution.md` §brownfield-inbox, Finding dispositions). A finding here names its spec, and `/{project}:analyze` applies the same rule's Verification trigger to a spec whenever it runs, so the gap comes back — as a finding that run must fix or defer, since a MUST-tier gap is blocking and a blocking finding is never waived; a SHOULD-tier gap may also be waived with its reason — when the spec is next worked on. The accepted cost is that a legacy spec nobody touches is never re-checked; that is the brownfield stance of letting adoption spread through the areas being worked on. An adopter who wants a particular gap tracked sooner records it with `/{project}:log`.

Because nothing is written, re-triggering the audit — after deleting and re-installing a rule file — reports again the gaps the re-installed security rule file's rules find, and a case they yield to another file's rule only where that file was re-installed too, and changes no file.

### Audit summary

Collect the findings by spec. **Post-Scaffolding Output** reports them; when there are none, the audit-summary block is omitted entirely.

## Hook Installation

After **Per-Agent Scaffolding** completes, manage the project's git pre-commit hook so generated artifacts (currently spec `dependencies:` and `references:` frontmatter, future generators if added) stay in sync on every commit, and its pre-push hook, which reports the code a push carries that no committed review covers (spec 084).

Four files participate, an inner and an outer file per hook, with different ownership models:

- **`.githooks/ductus-pre-commit`** is ductus-owned. Placed by the **Shared Files** manifest with `update` strategy; carries the `# managed-by: ductus` sentinel on line 2; rewritten on every `/ductus` run unless pinned in `.ductus/config.toml`. Holds the derivation orchestration (currently `ductus derive-dependencies --write --staged` and `ductus derive-references --write --staged` plus output staging). Both run with `--staged` so a commit only rewrites the specs it touches, never unrelated ones. An unreachable runtime **halts** the commit rather than skipping the pass: these primitives produce derived frontmatter the commit captures, so a silent skip would land values they had already superseded. That is safe to make blocking because the hook cannot outrun the binary — `/ductus` wires `core.hooksPath` and acquires the runtime in the same run, and `core.hooksPath` is local git config a clone never carries, so a fresh clone has no hook until `/ductus` has run. `git commit --no-verify` is the deliberate bypass. It runs from its project root, the directory above its own, whatever directory git starts it in, and lists staged specs from there, so a project that is a subdirectory of its repository behaves as one at the repository root (spec 059). After the writes it runs two read-only checks, either of which refuses the commit: `ductus check-corpus-links`, on a relative link under the spec root that resolves to nothing, and `ductus check-artifact-size --project-files --staged`, on a commit that grows a project file or one of its parts past `[artifacts] read-size-bytes`. It additionally runs `ductus label-criteria` once per staged spec — the acceptance-criterion labelling pass (spec 013), the backstop for a criterion typed by hand in an editor. That step keeps a *swallowed* failure, and the reason is blast radius rather than optionality: a missing `AC{n}` label is caught by `/ductus:analyze` and assigned on the next pass, so nothing wrong is committed, while a stale derived index is committed wrong data.
- **`.githooks/pre-commit`** is adopter-owned. Placed by the manifest with `create` strategy on first install; never overwritten thereafter. Initial content invokes the inner hook beside it, found from the stub's own location rather than from the repository root; adopters add their own pre-commit checks above or below that invocation.
- **`.githooks/ductus-pre-push`** is ductus-owned, placed and pinned as `ductus-pre-commit` is. For each ref a push updates it runs `ductus check-unreviewed-code --at` the pushed commit, skipping a ref the push deletes, and the primitive's exit status is the hook's: it reads `[review] unreviewed-push`, blocking by default. An unreachable or too-old runtime halts it, naming `--no-verify`, whatever the key says.
- **`.githooks/pre-push`** is adopter-owned, placed as `pre-commit` is, and invokes `ductus-pre-push` beside it with git's stdin.

This section's job is to wire git up to actually run the outer hook without clobbering whatever hook system the project already uses. Git runs a hook from the root of the work tree and reads a relative `core.hooksPath` from there (githooks(5)), which is not the project root when the project is a subdirectory of its repository (spec 059). So the value written names the hooks directory from the work tree. Compute two values before the ladder, from the project root:

- **`P`** — the project's path from the work tree: `git rev-parse --show-prefix`. Empty at the work tree's root, else ending in `/`.
- **`H`** — the hooks directory named from the work tree: `{P}.githooks`. At the work tree's root it is `.githooks`, the value every earlier `/ductus` wrote, so a project at its repository's root walks the ladder exactly as before.
- **The current `core.hooksPath`** — `git config --get core.hooksPath`, empty (exit status 1) when unset.

Detection runs in this order — first match wins:

1. **`core.hooksPath` is `H`** — already wired up. The manifest passes have already written `.githooks/ductus-pre-commit` and `.githooks/ductus-pre-push` (`update`) and, on first run, `.githooks/pre-commit` and `.githooks/pre-push` (`create`). Run `chmod +x .githooks/pre-commit .githooks/ductus-pre-commit .githooks/pre-push .githooks/ductus-pre-push` to ensure all four files are executable. Report `pre-commit hook already wired up`.
2. **`P` is non-empty, `core.hooksPath` is `.githooks`, and the work tree's root has no `.githooks` directory** — the value a `/ductus` run before spec 059 wrote from this subdirectory, naming a directory that does not exist, so no hook has ever run. Rewire it as case 5 does, under the same precondition, and report `pre-commit hook rewired: .githooks → {H}`. When the work tree's root does have a `.githooks` directory, the value is someone else's and case 3 applies.
3. **`core.hooksPath` points at any other path** — the project uses a custom hooks dir. Skip wiring; report a warning with the manual integration snippet below. This includes another ductus project's hooks directory in the same repository: a repository has one `core.hooksPath`, so the second project is warned rather than wired.
4. **A third-party hook system is detected** — any of `.husky/`, `.pre-commit-config.yaml`, `lefthook.yml`, or `lefthook-local.yml` exists at the project root **or** at the work tree's root (`git rev-parse --show-toplevel`). Skip wiring; report a warning with the manual integration snippet below. The work tree's root counts because a subdirectory project cannot see a marker there from where it stands, and `pre-commit` installs into `.git/hooks` without setting `core.hooksPath`, so no earlier case would notice it before this one set the value over it.
5. **No conflicts** — run `git config core.hooksPath {H}` and `chmod +x .githooks/pre-commit .githooks/ductus-pre-commit .githooks/pre-push .githooks/ductus-pre-push`. Report `pre-commit hook installed`.

**Precondition for a wired outcome (cases 1, 2 and 5).** When no non-comment line of `.githooks/pre-commit` names `ductus-pre-commit`, the file does not invoke the inner hook: it is a hook of the project's own, which the manifest's `create` pass left in place because the file already existed. Wiring it would run that hook and never ductus's passes, and in case 5 would activate a hook the project had not activated. So do not wire and do not report the hook wired: leave `core.hooksPath` as found, and report `pre-commit hook skipped — .githooks/pre-commit does not invoke ductus-pre-commit; see manual integration snippet above` with the manual integration snippet below. The shipped stub and the one before spec 059 both name `ductus-pre-commit` on their invocation line, and the `ductus-rename` migration re-points an older stub's `govern-pre-commit` line before this ladder runs, so a project whose outer hook is ductus's walks the ladder as before.

**Precondition for wiring (cases 2 and 5).** When `P` is non-empty and `.githooks/pre-commit` still invokes the inner hook with the line the stub shipped before spec 059, `./.githooks/ductus-pre-commit`, do not wire. That line runs from the work tree's root, where this project's inner hook is not, so every commit would fail on it; and the file is adopter-owned, so `/ductus` does not edit it. Report `pre-commit hook not wired: .githooks/pre-commit runs ./.githooks/ductus-pre-commit from the repository root — replace that line with "$(dirname "${BASH_SOURCE[0]}")/ductus-pre-commit" and re-run /ductus`. At the work tree's root the line works as it always has, and the precondition does not apply.

The detection ladder does not treat `.githooks/pre-commit` itself as a ductus-managed file: the outer file is adopter-owned, so its presence is not a signal that ductus installed it.

**The pre-push pair is wired with the pre-commit pair**, since git reads both from `core.hooksPath`, and the ladder's report covers both. On a wired outcome, when no non-comment line of `.githooks/pre-push` names `ductus-pre-push`, the file is a pre-push hook of the project's own: report `pre-push hook skipped — .githooks/pre-push does not invoke ductus-pre-push; see manual integration snippet above` beside the ladder's report.

**A first adoption seeds the project review record.** A greenfield run or a first adoption applies no migration (**Pre-run Migrations** step 4), so once the ladder has run, invoke `write-review` with `seed` alone, which writes `specs/review.md` under the configured spec root and leaves an existing one as it is. The pre-push hook reports a commit holding no project record as not examined, and a seed's window starts after the commit that adds it, which carries this run. Report `project review record seeded: specs/review.md` when its result's `seed` reads `written`. An update seeds it through the `project-review-record` migration.

The two frontmatter derivations are **runtime primitives**, not shipped scripts: `ductus derive-dependencies` and `ductus derive-references` (spec 067, `adopter-generator-promotion`). They arrive with the runtime `/ductus` acquires, so there is nothing to scaffold, refresh, or pin — a generator fix reaches adopters through the version bump that ships the binary. The pre-existing `.ductus/scripts/` entries were removed by the `generator-primitives` migration.

### Manual integration snippet (for skip cases)

When detection skips installation (cases 3 and 4 above, or an outer hook that does not invoke the inner one), report this message to the user, with `{P}` substituted (empty when the project is the repository root):

> The `ductus` pre-commit hook was not wired up because your project already uses an existing hook system. To get automatic spec-deps regeneration on every commit, add this line to your existing pre-commit chain:
>
> ```bash
> ./{P}.githooks/ductus-pre-commit
> ```
>
> and this line to your pre-push chain, with git's stdin, to have each push checked for code no committed review covers:
>
> ```bash
> ./{P}.githooks/ductus-pre-push
> ```
>
> Hook runners run from the repository root, so the path names the hook from there. The shipped hook script finds its project from its own location, and is idempotent and safe to call from another hook runner.

### Pinning

The hook files are subject to `.ductus/config.toml` `pinned.files`, but the meaning differs by ownership:

- **`.githooks/ductus-pre-commit`** and **`.githooks/ductus-pre-push`** are the only files pinning is meaningful for. A pinned inner file uses `skip` strategy instead of `update` — `/ductus` does not overwrite it across releases. Useful when an adopter has customized ductus's generator orchestration and does not want it reset.
- **`.githooks/pre-commit`** and **`.githooks/pre-push`** are `create`-strategy and never overwritten after first run regardless of pinning. Listing it in `pinned.files` is harmless but has no effect.

The Hook Installation section above still runs and may set `core.hooksPath` regardless of pinning.

## What This Command Does NOT Do

- Modify `README.md` — the project's README is its own
- Create feature specs — the user does that via `/{project}:specify`
- Fill in AGENTS.md content — that requires project-specific knowledge
- Fill in system.md content — that requires architectural decisions
- Make git commits — the user decides when to commit
- Write findings to `specs/inbox.md` — the security audit reports its gaps and writes nothing; the inbox holds what a person logs
- Run `/{project}:configure` — that happens after adoption, interactively
- Delete an agent's adopted tree — manual cleanup

## Edge Cases

- **Unknown agent key in `--agents=`** — stop before scaffolding; report the unknown key with the list of valid keys.
- **All supported agents already adopted with `--add-agent`** — show the prompt with all agents pre-selected; if the user confirms with no additions, treat it as a routine update and continue silently.
- **The agent's settings file already has entries beyond the bootstrap** (**Permission Setup** resolves it per layout — `settings.local.json` for `claude-style`) — only add the seed's missing entries and remove its retired ones (**Permission Setup** in `ductus.md` lists them). Do not overwrite, deduplicate, or reorder entries added by `/{project}:configure` or by the user.
- **`ductus.md` content already matches the version on disk** — when the manifest's `update` strategy compares fetched content to the installed file, identical content reports as "unchanged" and avoids a redundant write. Same rule applies to per-project `configure.md` and other update-strategy files.
- **Pinned `ductus.md` in `.ductus/config.toml`** — the manifest's `update` strategy still skips the file (no overwrite), and the **Pre-flight Phase**'s self-update check never writes pinned files even on the stale-detect path. The check byte-compares anyway: matching upstream → recorded as `current`, no output; divergent from upstream → recorded as `pinned-divergent`, the run continues, and a single advisory line is printed in the post-scaffolding output. A pinned `ductus.md` will not pick up upstream changes until the pin is removed, but the user is told once when the pin is currently suppressing real divergence.
- **Self-update check sees a stale `ductus` in an unselected adopted agent** — the check is scoped to selected agents only. The unselected agent's stale copy is not diffed, not written, and does not trigger the abort; it will be detected the next time the user runs `/ductus` against it.
- **Self-update small fetch fails** — clean abort with the error message defined in **Pre-flight Phase → Self-update check → Small fetch**. No `ductus.md` writes occur, and the archive fetch is skipped. The user re-runs after the transient failure clears.
- **Archive fetch or extract fails** — clean abort with the error message defined in **File Fetching → Archive fetch and extract**. The pre-flight phase has already passed by this point, so no additional `ductus.md` or ductus-wiring writes are pending; the user re-runs after the transient failure clears.
- **A required source file is absent from the extracted archive** — warn `Source not found in archive: {source-path}; skipping.` and continue with the remaining manifest entries. Preserves the per-entry "do not abort on a single fetch error" guarantee at the entry level even though the archive itself is fetched once.
- **First-run prompt with no detected dirs and only one supported agent** — the prompt still appears (the agent must be explicitly chosen), but the single agent is pre-selected. Confirming is one keystroke.
- **Running `ductus.md` cannot infer its own install path** — fall back to no pre-selection in the first-run prompt. The user picks explicitly.
- **ductus runtime not live (State B)** — the **Pre-flight Phase** acquires the pinned release into the store, materializes the pointer, and registers the runtime per the agent's `mechanism` (writes the MCP config for a `write-file` agent — Pi's bridge waits for the **Bridge** step of **Pi layout**, after the archive is extracted), adds each of those writes that happened to the **deferred-restart set**, and continues the run through the CLI at `{pointer-path}`, surfacing in the **Closing restart** at the end whether or not it wrote anything.
- **ductus wiring file is malformed JSON** — the wiring write does not touch the file. `/ductus` skips wiring and warns the user to repair it; the runtime is still acquired and the pointer still materialized, so the next run wires it once the file parses. A hand-maintained config is never clobbered.
- **ductus store probe cannot run or is denied** — the run is classified as State B and acquisition proceeds. Acquisition is idempotent, so a false negative costs a version comparison rather than a redundant download. Detection never hard-fails on a host without shell.
- **Stale `ductus.md` on an adopter who has never wired ductus** — both pre-flight checks contribute writes (a fresh `ductus.md` and the ductus wiring), but the **Pre-flight abort** emits one combined message and the user restarts once, not twice — except on Pi, whose bridge is written only after the archive is extracted, so it costs a second restart.

## Post-Scaffolding Output

After scaffolding, display:

- The source line **Source resolution** emitted in pre-flight, repeated — `Source: {source-label}` — so the summary says which release the files above came from
- Summary of files created, updated, unchanged, skipped, pinned, merged, and removed — grouped by agent for per-agent files, with shared files in their own group
- Each destination `apply-manifest` names in `modes-kept`, one line apiece: `mode kept: {path} — this run could not set it to the source's mode` (another user's file, or one flagged immutable)
- Placeholder substitutions applied, as `apply-manifest` reports them: the total alongside the number of entries that ran substitution (`N substitutions across M files`). Both numbers, never just the total — zero across twenty substituted files is a malformed or incomplete map, while zero across zero is a manifest of pinned and skipped files behaving correctly, and one number cannot tell an operator which they are looking at.
- For each scaffolded agent, the agent's `rules_file_note` from the registry
- Hook installation status — one line: `pre-commit hook installed`, `pre-commit hook already wired up`, `pre-commit hook rewired: .githooks → {H}`, `pre-commit hook not wired: …` (the pre-059 outer-stub precondition, with its replacement line), `pre-commit hook skipped — .githooks/pre-commit does not invoke ductus-pre-commit; see manual integration snippet above`, or `pre-commit hook skipped — existing {husky|lefthook|pre-commit-py|core.hooksPath} detected; see manual integration snippet above`, and beside it, when it applies, `pre-push hook skipped — .githooks/pre-push does not invoke ductus-pre-push; see manual integration snippet above`, and on a first adoption `project review record seeded: specs/review.md`.
- Each other selected agent whose stale `ductus.md` the self-update check overwrote and continued past, one line apiece: `{agent}: ductus.md updated from {source-label}; takes effect in its next session` (`ductus.md` §Self-update check)
- Any fetch failures encountered, and each language whose `.gitignore` patterns were not appended, with its reason (`ductus.md` §Shared Files **.gitignore** step 5)
- The temp directory this run fetched and extracted into, one line: `temp directory: {tempdir} — left for the OS to sweep` (**File Fetching → Cleanup** in `ductus.md`)
- Each line a migration of §Pre-run Migrations reported, verbatim and in the order reported: its summary lines, its warnings, and a declined file's line, such as `constitution-relocate`'s for a project's own `constitution.md`
- Each manifest entry skipped because its source was not in the archive (`apply-manifest`'s `source-missing`), one line apiece: `Source not found in archive: {source-path}; skipping.` (`ductus.md` §Per-file resolution)
- Each path under `specs/` this run's migrations made dirty (§Pre-run Migrations), project-relative, one line apiece: `changed by a migration: {path} — commit it with this run's other changes`
- The Frontmatter Migration's refusal, repeated verbatim, when its precheck refused (§Frontmatter Migration)
- Each feature `spec.md` directly under the spec root that has no frontmatter (no leading `---` block), project-relative, one line apiece: `no frontmatter: {path} — {analyze} reads it as a hard fail until it has frontmatter`, `{analyze}` being analyze in the adopted agent's own invocation form, as the next steps render it (027's scenario `a-first-adoption-runs-no-migration`). A frontmatter block that does not parse is not one of these; analyze reports it
- Unknown config keys (if any) — one line per key outside what `ductus.md` §Project Configuration documents, in each section this run read: `unknown config key: [{section}] {key} (.ductus/config.toml) — this version of ductus does not read it` (§Project Configuration → **Unknown keys**)
- Pinned `ductus.md` advisory (if applicable — see below)
- Security audit summary (if applicable — see below)
- Next steps (varies by mode):

### Closing restart

When State B ran, or the **deferred-restart set** is non-empty, append a closing message after the summary, as the last thing the run says. The set holds only the writes that happened (**State B** step 5), so a State B run can arrive here with it empty, and the message says what this run actually did. When the set holds the wiring — this run wrote the agent's MCP file, or for Pi the **Bridge** step wrote the bridge:

> **`ductus` was wired in this run and the work above is complete.** Every primitive ran through the CLI at `{pointer-path}`. Start a new session so the MCP server loads and the pipeline commands call the same primitives as tools.

The restart is for the **tool surface**, not for unfinished work — that distinction is the whole point of moving this here, and the message says which so the operator does not re-run `/ductus` expecting it to do more. One restart, not two: migrations, the archive fetch, Shared Files, and every scaffolding step already happened. An adopter carrying a `ductus.md` that predates the Pre-flight Phase still pays the separate self-update hop, because a copy that cannot execute this phase cannot be talked into it.

Three variants:

- **The registration was already in place**, so State B wrote no wiring: never say it was wired in this run. Say the work above is complete and every primitive ran through the CLI at `{pointer-path}`, that `ductus` is registered for this project but its server is not live in this session, and that the operator should approve the project's MCP server if their agent asks (on Pi, trust the project) and check that it starts, then start a new session.
- **The wiring was skipped** because the agent's MCP file is not valid JSON: acquisition still happened and the pointer exists, so the work above still completed by CLI. Say the registration was skipped and name the file, rather than promising a tool surface that will not appear.
- **State A, live but stale, or its pointer re-made**: the set holds the acquisition, the pointer's repair, or both, and nothing else. Say the work above is complete, that the runtime was updated to `{version}` or that the project's `{pointer-path}` was brought up to date with it (whichever the set holds), and that a new session restarts the server on it.

Nothing is emitted when a State A run leaves the set empty — a current, live runtime has no restart to announce, and a line saying so would be noise on every run.

### Pinned `ductus.md` advisory

If the **Pre-flight Phase** recorded any selected agent as `pinned-divergent` (the installed `ductus` file — the §Derived values **`ductus` install path** row: `{config_dir}/commands/ductus.md` for `claude-style`, `{config_dir}/prompts/ductus.md` for `pi` — is listed in `.ductus/config.toml` `pinned.files` and differs from upstream), append one advisory line per divergent agent after the file summary and before next steps:

> {agent}: ductus.md pinned, upstream has changed.

The advisory is omitted when no agent is `pinned-divergent` — adopters whose pinned version still matches upstream see nothing; adopters with no pin see nothing. The running agent's `stale` path aborts before this output is ever produced, and another agent's stale copy is reported among the agents updated, so the advisory is only ever about pinned files.

### Security audit summary

If the **Security Audit (brownfield)** section ran and produced one or more findings, append this block to the file summary — rendering each command in **the adopted agent's own invocation form**, per the **Invocation** row of **Derived values**, exactly as the next-steps list below does. The colon form here is the `claude-style` default; a Pi adopter is shown Pi's own name for each command, though the colon form runs there too through the bridge's alias (spec 064):

```text
Security audit: {N} gap(s) in {M} existing spec(s) — nothing was written.
  {NNN-feature}
    {Rule ID}: {affected artifact path} does not address — {one-line summary}
Each gap resurfaces when /{project}:analyze next runs on its spec. Run it on a spec to fix or defer its gaps now (a SHOULD-tier gap may also be waived), or /{project}:log one to track it.
```

One `{NNN-feature}` group per spec with a finding, each listing every finding for that spec — no cap, because a truncated list reads as the complete one. Omit the block when:

- The audit did not run (trigger conditions did not fire — greenfield run, or routine re-run with rule files already present), OR
- The audit ran but produced no findings (no rule found a gap it owns in any existing artifact).

This summary hands off to `/{project}:analyze`, which dispositions each gap in the run that finds it.

### First run (no earlier adoption found)

---

**ductus adopted successfully.**

Adopted agents: {comma-separated `name` of selected agents}.

Next steps (render each command in **the adopted agent's own invocation form** — the **Invocation** row of **Derived values**: `/{project}:<name>` for `claude-style`, `/{project}-<name>` for `pi`. The colon form below is the `claude-style` default; a Pi adopter is shown Pi's own name for each command, though the colon form runs there too through the bridge's alias (spec 064). When several agents were adopted, render the list once per agent under its name):

1. Run `/{project}:configure` in each adopted agent to apply the full permission set.
2. Fill in `AGENTS.md` — tech stack, project structure, code style, testing conventions, gotchas.
3. Fill in `specs/system.md` — architecture, request lifecycle, shared infrastructure.
4. Use `/{project}:log` to record any known issues or bugs into `specs/inbox.md`.
5. Run `/{project}:groom` to walk the inbox and route each item to its proper spec or scenario.
6. Create your first feature spec: `/{project}:specify {feature description}`.
7. The deterministic runtime is already acquired and wired by this run — you do not install it. See [The runtime](https://github.com/stonean/ductus#the-runtime) in the ductus README for how it is pinned and upgraded.

To adopt an additional agent later, re-run `/ductus --add-agent`.

When Pi is among the adopted agents, add: **Pi loads this project's `.pi/` resources, the `ductus` bridge included, only after you trust the project.** An interactive start prompts for it; a non-interactive run needs `--approve`, or `defaultProjectTrust: "always"`.

Tip: `specs/` is plain markdown and works in any PKM tool (Obsidian, Logseq, Foam) or as a published site (Quartz, MkDocs). Pick whichever fits your workflow, or none.

---

### Update mode (earlier adoption found)

---

**ductus updated successfully.**

Updated agents: {comma-separated `name` of selected agents}.

Review changes to updated files and commit when ready. To adopt an additional agent, re-run `/ductus --add-agent`.

When Pi is among the updated agents, add: **Pi loads this project's `.pi/` resources, the `ductus` bridge included, only after you trust the project.** An interactive start prompts for it; a non-interactive run needs `--approve`, or `defaultProjectTrust: "always"`.

Tip: `specs/` is plain markdown and works in any PKM tool (Obsidian, Logseq, Foam) or as a published site (Quartz, MkDocs). `/ductus` keeps the deterministic runtime current on every run — see [The runtime](https://github.com/stonean/ductus#the-runtime) in the ductus README.

---

## Idempotency

This command is safe to run again. Files with `update` strategy are always overwritten with the latest `ductus` version — unless pinned in `.ductus/config.toml`, in which case they are skipped. Files with `create` strategy skip existing files. The `.gitignore` merge checks for the `# ductus` marker before appending. `skip` strategy files are never overwritten.

Re-runs are additive across agents — adopting a new agent leaves existing agents' files untouched.

## Directory Creation

Create intermediate directories as needed (e.g., `specs/`, `specs/templates/`, and — by layout — `{config_dir}/commands/{project}/` for `claude-style`, or `{config_dir}/prompts/` and `{config_dir}/extensions/` for `pi`).

Throughout this command, every `specs/…` destination — the §Shared Files manifest rows of `framework/bootstrap/ductus.md` (`specs/system.md`, `specs/inbox.md`, `specs/rules/…`, …), the directories created here, and the spec-root named in the §Post-Scaffolding Output — is written under the configured `[paths] specs-root` (default `specs`, resolved in §Collect Project Inputs of `framework/bootstrap/ductus.md`). The literal `specs/` paths in the manifest tables and prose are the documented default; substitute the configured name when the operator has set one. This keeps the manifest readable while honoring the override (spec 040).

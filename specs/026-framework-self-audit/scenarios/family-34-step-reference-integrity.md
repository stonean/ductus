---
section: "Check Families"
---

# Family-34-step-reference-integrity

## Context

A command file under `framework/commands/` numbers its Instructions steps and then refers to them in prose — "settled in step 4", "the confirmation in step 3 carries", "refused by the primitive in step 5". The numbers are the only binding between the reference and its target, and nothing checks that a referenced number names a step that exists.

They drift the moment a step is inserted or removed, because removing one renumbers every step after it while the prose keeps the old numbers. Spec 054 removed two steps from `specify.md` and one from `consolidate.md` and left four stale references behind:

- `specify.md` named `create-feature` at step 6 in two places after it moved to step 5 — once in the branch-scoped sanitization note, once in the `ductus exec` reduction note.
- `consolidate.md`'s step 2 said "the confirmation in step 4 carries" after the confirmation moved to step 3.
- `consolidate.md`'s step 5 said "even though step 5 established the same fact", which had been step 6 pointing at step 5 and silently became a **self-reference** — the degenerate case, and the one least likely to be noticed by reading, since the sentence still parses.

**Three of those four are outside any exact check, and the family says so rather than implying otherwise.** Renumbering shifts a reference onto a *different existing* step: after the removal `specify.md` still had a step 6 (`writeSpecBody`) and `consolidate.md` still had a step 4 (`rewrite-spec-links`), so all three of those references resolve — they simply resolve to the wrong step. Only the self-reference is detectable without knowing what each step *does*. Deciding that "step 6" should now read "step 5" means matching prose against step content, which is a heuristic, and a family that fires falsely on a correct reference is worse than the silence it replaces — the standard [045](../../045-decision-state-drift-detection/spec.md) applied when it rejected the criterion-supersession check at 455 pairs.

All four were caught by a human re-reading the files during an unrelated review. Nothing in the test suite, the pre-commit hook, or the 33 existing `/audit` families would have reported any of them, and the runtime's own procedure parser is no help: it reads the numbered steps to build a `Procedure` and never looks at the prose between them.

This is the shape `/audit` already exists for — two things that must agree with nothing making them agree — and it is a **diligence dependency**, which [§design-principles](../../../framework/constitution.md#design-principles) rejects outright. The existing step-ordering tests (`runtime/tests/two_spec_commands.rs`, `runtime/tests/specify_command.rs`) assert what each step *dispatches*, which is why they caught the renumbering itself and said nothing about the prose describing it.

## Behavior

A new `/{project}:audit` family asserts that every `step N` reference in a command file resolves to a numbered step that file actually has. That is a narrower guarantee than "the references are correct", and the difference is stated wherever the family is described rather than left to be discovered: one of the four defects that motivated it is in reach, and three are not.

- **Subject:** each `framework/commands/*.md`, plus `framework/bootstrap/ductus.md`, which numbers its procedure the same way; the retired `framework/bootstrap/govern.md` is a stub with no procedure (049's AC14) and is not read. The generated copies under the host command directory are **not** a second subject — auditing them would report the generator rather than a defect, exactly as Family 28 states for `audit.md`.
- **Step set:** derived from the file's own top-level numbered Instructions lines, never hardcoded — a hardcoded expectation would be a second copy of the fact under test. A file counts as carrying a *procedure* only when those numbers form a single ascending run starting at 1, with at least three of them; anything else is several lists sharing a heading and is named rather than examined (see Edge Cases).
- **Reference set:** derived from prose mentions of the form `step N` and `steps N–M` / `steps N and M`, case-insensitive.
- **Finding:** a reference whose number is outside the file's step set. Reported per file with the referencing line, the number named, and the range that does exist.

Two additional findings, because both were real in the 054 case and neither is caught by existence alone:

- **Self-reference.** A step whose own prose refers to its own number. It resolves, so an existence check passes it, and it is almost always the residue of a renumbering — the 054 case is exactly this.
- **Discontinuous numbering.** A file whose steps do not run `1..n` without gaps. This is what a partial removal leaves, and it makes every reference after the gap ambiguous rather than wrong.

The family reports; it never repairs. Which number a stale reference *should* name is a judgment — the renumbering may have been the error — and a rewrite that guessed wrong would be worse than a precise report, the same stance Family 26 takes on broken relative links.

## Edge Cases

- **An empty step set is a finding, not a pass.** A command file whose steps failed to parse yields zero steps, and every reference in it is then trivially out of range — or, if the reference extraction failed too, two empty sets agree and the check reports clean. Both are the false green `/audit` exists to prevent, so the family fails closed on an empty extraction from a file that has an Instructions section, matching Families 17, 18, 23, and 28. **Never held as written**: at `8edc39c4` and since, a file whose Instructions section yields no numbered step is named in `not-a-procedure`, as the next case says, and what fails closed is an empty examined set and a result the family cannot render.
- **A file with no numbered steps at all is out of subject, not a failure.** `help.md` carries no numbered step; it contributes no steps and no references, is counted as examined rather than skipped, and is named in `not-a-procedure` with the files below that hold several lists. (`log.md` was named here too, but its Instructions are a four-step procedure, examined like any other.)
- **`MD029` is disabled for these files, so numbering is not self-correcting.** `.markdownlint-cli2.jsonc` turns off the ordered-list continuity check because `<!-- audit:ignore-promotion -->` markers between steps structurally break it. That is precisely why the discontinuity check belongs here — the one tool that would have noticed was deliberately switched off, for an unrelated reason.
- **Prose naming a step in another file.** A command that refers to another command's step ("groom's step 3") must not be resolved against the citing file's own step set. The extraction is anchored to a bare `step N` with no intervening file or command name; a qualified reference is not a subject.
- **A step of a named section is another list's step.** A `step N of §X` or `step N of **§X**` reference numbers a step of section X, wherever that section lives, so it is qualified like `X's step N`: neither resolved against the citing file's steps nor counted. [071](../../071-command-reference-split/spec.md)'s pointer rewrite put three into `implement.md`'s Instructions — `step 5 of **§Walk through tasks (per task, in order)**` twice and `step 5 of **§Completion gate (after all tasks)**` once, each in `.ductus/reference/implement.md` — and the family resolved each against implement's own step 5, which exists, so nothing was reported. Those three were in the subject, so no count showed them. Measured 2026-10-26 over the 19 command and bootstrap files at `e6b43796`: `references-out-of-subject` went from 83 to 80 and no other count changed, the three leaving it being the same form outside Instructions (`groom.md`'s "This command grooms inbox items" bullet, `implement.md`'s "Spec edits, plan edits, or new tasks discovered mid-implement" bullet and its "Nothing is written to `specs/inbox.md`" bullet).
- **The markdown-only reference sections renumber independently, and are counted rather than resolved.** Several command files carried a `## Markdown-only reference` whose sub-procedures restart at 1; since [071](../../071-command-reference-split/spec.md) each is its own file under `framework/reference/`, outside the step subject (the sections its command reaches are a second subject, scenario [`family-34-reference-section-reachability`](family-34-reference-section-reachability.md)), and a numbered list elsewhere in a command file restarts the same way. Those are separate lists, so the subject is the Instructions section alone and mentions elsewhere land in `references-out-of-subject` — 96 of them across the corpus when this was written, 83 after 071, 80 over `e6b43796`'s files once a step of a named section counted as qualified (above), and 90 on 2026-10-26 at `606b23a0`, after `b0b1f9d0` added ten such mentions to the two bootstrap files; each figure is the count on its own day — so a clean result is never read as *every step reference in the file resolves*.
- **A file whose Instructions holds several numbered lists is not a subject.** `amend.md` restarts at 1 under each `###` subsection and `status.md` uses three separate one-item lists; both are legitimate authoring, and MD029 is disabled here so nothing pushes them to be otherwise. Merging those into one step set and resolving against it would invent findings — the one failure this family must not have — so they are named in `not-a-procedure` instead. `check-step-references` names `amend.md`, `audit.md`, `help.md` and `status.md` in `not-a-procedure`; every other examined file carries one procedure.
- **Retired numbers are not a case here, unlike Family 28.** Audit family numbers are permanent identifiers with deliberate gaps; command steps are positional and must be contiguous, so a gap is a defect rather than a stable state.
- **The result is bounded, and the family reads the file form.** The primitive's lists move to the file `lists-file` names past `[artifacts] read-size-bytes`, as `CHECK_STEP_REFERENCES`' description states. In that form the family reads `findings`, `examined` and the other lists from the file, and a file it cannot read, or one lacking a list, is a `(precondition)` finding saying no step reference was checked, never an empty result (`5e00b87bd`, `BE-PAYLOAD-001`; `scripts/tests/test-step-reference-integrity.sh`).
- **A result the family cannot render is a finding.** The script renders the primitive's result with `python3`; a missing `python3`, output that is not JSON, or a finding missing a field would otherwise end the render with nothing printed and the family exiting 0. Each is a finding with exit 1 (since 2026-10-26, 071's re-review).

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

*None yet.*

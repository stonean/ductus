---
status: in-progress
dependencies: [050-constitution, 072-governing-documents-stay-within-one-read, 087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file]
cross-spec-impact: [050-constitution, 063-oversized-artifacts-warn-with-a-fix, 066-audit-records-and-the-completion-gate, 067-analyze-and-audit-checks, 072-governing-documents-stay-within-one-read, 075-agents-md-holds-what-every-session-needs, 079-review-and-analysis-work-converges]
next-criterion: 5
---

# 089 — The pipeline's own cost is stated and bounded

A spec that adds a check, an audit-record field or a primitive states what a run of it costs and what it retires, and the governing documents and each command with its reference are held to size ceilings no higher than one read, so the pipeline's own cost is stated where it grows and bounded where it is loaded.

> **Signpost:** [079 — Review and analysis work converges](../079-review-and-analysis-work-converges/spec.md) raised `framework/constitution.md`'s ceiling to the 50,000-byte read size for its AC34's definition of a real bug, which AC2 and the Resolved Questions state.

## Motivation

- §design-principles held "Use what a task needs, and no more" ([050](../050-constitution/spec.md)'s AC26), which bound what a task used, not what the pipeline added. Spec 079's Motivation named a tie-breaker, that process cost never weighs in a recommendation (owner, 2026-10-27), which neither `AGENTS.md` nor the constitution held at `47cae941` (`grep -iE 'process cost|cost never'`); `AGENTS.md`'s Workflow had each option state the reopens and review runs it starts (owner, 2026-11-04; its *Weigh what an option starts against what it delivers*), which bound a recommendation, not a design. Specs 078 and 079 each answered a convergence problem by adding primitives, four and three (`framework/runtime-tools.txt`'s history), and 081 and 082 by widening existing ones; only 081 retired one, `check-review-freshness` (its AC3).
- `scripts/lint-governing-size.sh` held `AGENTS.md` and `framework/constitution.md` to 50,000 bytes each ([072](../072-governing-documents-stay-within-one-read/spec.md)), and both sat near it: 49,475 and 49,519 bytes at `6e9c96bf` (`wc -c`), 98,994 together, loaded through `CLAUDE.md` before any command ran. A cut with no lower ceiling regrows to the old one. No ceiling named a command and its reference: at the same commit `analyze`'s pair was 104,472 bytes (37,034 + 67,438) and `review`'s 101,788 (37,760 + 64,028).
- [087](../087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md) lets a project file keep an index and move its sections into parts that are measured as the file, so a cut to a lower ceiling can move a section rather than drop it.

## Behavior

- A spec that adds a check, an audit-record field or a primitive states in its body what a run of it costs, in a unit it can measure (model turns, bytes loaded, commits or wall time), and which existing check, field or primitive it retires, or why none.
- `AGENTS.md` sits under a ceiling below 50,000 bytes, at the size its cut reaches rounded up to the next 1,000, and `framework/constitution.md`, each command file and each reference file under the 50,000-byte read size, checked on every commit by `scripts/lint-governing-size.sh`. Each is cut to fit by the routes 072 and 075 name, retiring, merging, or moving a rule to the check that enforces it or to the one command that applies it, or by moving a section into a part (087). Sizes are bytes by `wc -c`.

## Edge Cases

- A governed file that is absent or cannot be read fails the check naming it, never passes as under its ceiling.
- A new command file or reference file is held to the read size from its first commit, with no ceiling row to add.
- A spec that adds a check, field or primitive and retires none states why none, which satisfies the rule; one stating neither cost nor retirement is deferred.

## Cost

Measured on a Darwin arm64 machine, in `git clone --local` copies of this repository: the lint at `54f697d7`, the commit that lowers the ceilings, against the lint as it stood at `b6475ca2`, which no commit changed before `54f697d7`. Wall times are `/usr/bin/time -p`'s, whose resolution is 0.01 s, over 10 consecutive runs each.

- **The size lint, on every commit (the hook) and every CI run (step (o)).** `scripts/lint-governing-size.sh` spawns 8 git processes a run, against 4 before. The count comes from a `git` shim first on `PATH` that logs each call. Each single-file row is one `ls-files --error-unmatch` and one `cat-file -s`. Each glob row is one `ls-files -s` and one `cat-file --batch-check`, however many files it matches: 30 at `54f697d7`. Wall time is a median 0.08 s a run, range 0.08 to 0.08, against 0.02 s, range 0.02 to 0.03.
- **What each `/analyze` run reads.** Each run loads the descriptions of `check-artifacts`, `check-artifact-size` and `write-analysis`, which grew 3,018 bytes from `d963a791`: 2,369, 248 and 401. Those are the UTF-8 bytes of each constant's string, as `wc -c` counts them. `framework/reference/analyze.md` shrank by 19,639 bytes. A run reads that file by section, so what it saves depends on the sections it reads.
- **What it retires.** No check, field or primitive. It widens an existing check's subject, the lint's, to the command and reference files, and adds no new check.

## Acceptance Criteria

- [x] AC1: `framework/constitution.md` §design-principles states that a spec adding a check, an audit-record field or a primitive states what a run of it costs in a measurable unit, and which existing check, field or primitive it retires, or why none.
- [x] AC2: `scripts/lint-governing-size.sh` holds `AGENTS.md` to a ceiling below 50,000 bytes, set at the size its cut reaches rounded up to the next 1,000 bytes, and `framework/constitution.md`, each `framework/commands/*.md` and each `framework/reference/*.md` to the 50,000-byte read size, fails naming the file, its size, its ceiling and its fix when one is over, and a test proves each ceiling fails when exceeded and passes at it.
- [x] AC4: 085, 086, 087 and 088 each state in their spec what a run of what they add costs, in a measurable unit, and what they retire, or why none, before any of them reaches `done`; each carries this spec in its `cross-spec-impact:` or a signpost back-linking it.
- [x] AC3: Every file the script governs is at or under its ceiling at the commit that lowers the ceilings, and `scripts/audit/run-all.sh` passes there.

## Applicable Rules

- `QUAL-TEST-001` — each ceiling's test fails with the ceiling removed.

## Open Questions

*None — all resolved.*

## Resolved Questions

- **The cost statement is a hard filter** (the agent's recommendation, adopted by the operator, 2026-11-25): a §design-principles bullet, so a design that states neither a run's cost nor what it retires is redesigned or deferred, as that section's preamble binds every principle in it. Rejected: an advisory prompt outside §design-principles, under which a design that skips it ships.
- **It binds every spec not yet `done` when it lands** (the agent's recommendation, adopted by the operator, 2026-11-25): 085, 086, 087 and 088 each state a run's cost and what they retire before their `done`, judged at each one's analysis. Rejected: binding only specs specified after it, under which the four open designs ship without the statement.
- **Sizes are measured in bytes alone** (the agent's recommendation, adopted by the operator, 2026-11-25): the ceilings bind bytes, and the governing documents' session-start load is their bytes, which `wc -c` measures the same way at any commit. Rejected: a before-and-after token comparison from Claude Code's session transcripts, which measures the same load through a tokenizer with session-to-session variance.
- **Each governing document's ceiling is set at the size its cut reaches, rounded up to the next 1,000 bytes** (the agent's recommendation, adopted by the operator, 2026-11-25): every cut the routes of 072 and 075 allow is made first, so the ceiling marks where the document's required content ends, which a lower one would cut into and a higher one would let regrow. The cuts reached 38,673 bytes for `AGENTS.md` (`4a4ab858`) and 48,999 for the constitution (`24ca810b`), so their ceilings were 39,000 and 49,000. Rejected then: fixed numbers chosen from an inventory before the cut, and keeping the constitution at 50,000. The constitution's ceiling is now the 50,000-byte read size (the operator's decision, 2026-12-09): spec 079's AC34 gave it the definition of a real bug, 263 bytes at its shortest, when it had 9 bytes to spare, and the cuts found that dropped nothing came to 130 bytes, every other sentence checked being asserted by a criterion or cited by a command. Rejected: cutting §text-first-artifacts' reasons for staying text-first, which 021's AC1 keeps verbatim.
- **Each command file and each reference file is held to the 50,000-byte read size, per file** (the agent's recommendation, adopted by the operator, 2026-11-25), the ceiling `check-artifact-size` holds every spec artifact to (063) and `scripts/lint-governing-size.sh` held the governing documents to (072), so every one stays one read. A command file loads whole on each run and a reference is read by section (each command with a reference opens its Instructions with *Where a named section lives*, which says to invoke `read-section` rather than read the whole file), so a command and its reference are never one load. `framework/reference/analyze.md` (67,438 bytes) and `framework/reference/review.md` (64,028) exceeded it and were cut to fit; every command file was under it (`review.md` the largest at 37,760; `wc -c`, 2026-11-25). Rejected: a ceiling per file set at each cut's size, 30 numbers; and one over each command with its reference, a sum no load reads.
- **Why split from 079-review-and-analysis-work-converges:** 079 makes a review and an analysis converge on a spec's own work, and this spec bounds what the pipeline costs to load and has each addition state its cost. They share the constitution, the command references and the size lint because each edits them, and 079's AC34 raised this spec's constitution ceiling (the signpost above).

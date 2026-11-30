---
section: "Link and reference integrity"
---

# Orphaned-reference-check

## Context

[027](../../027-bootstrap-migration-registry/spec.md)'s
`migration-chain-reference-integrity` requires that an adopter-owned file left
pointing at a framework-owned path which no longer exists is **reported**. Two
real instances surfaced during the adopter bootstrap 048 AC10 called for: a
`CLAUDE.md` `@import` left dangling by `ductus-rename` moving the file
`constitution-relocate` had pointed it at, and a `.githooks/pre-commit` calling
generators two migrations had relocated out from under it.

That scenario settles *what* the rule is and *where* it is surfaced — the
durable home is **§Project-level consistency (advisory)** in `.ductus/reference/analyze.md`, with the
bootstrap's migration batch as a second call site. This scenario is the runtime
half: the primitive both call sites invoke, so one rule has one implementation
rather than two that can disagree (the former Family 19 / `mechanical_sweep`
pairing, retired by spec 081, is what that cost when it was unavoidable; here it
is avoidable).

## Behavior

**`check-orphaned-references` reports adopter-owned files whose references to
framework-owned paths do not resolve.** It reads the adopter-owned referrer set,
extracts the framework-owned paths each names, tests each against the
filesystem, and returns one finding per path that fails to resolve — the
referring file, the missing path, and the line. Read-only: it reports, never
repairs, because the adopter may have hand-edited the reference and a wrong
rewrite is worse than a precise report.

**Attribution has two modes and the result names which one ran.** When
`framework/migrations.toml` is readable in the project tree — a framework
checkout — each finding carries the entry whose `target_paths` covers the
missing path, and the result reports `attribution: "registry"`. When it is not
— every adopter checkout, at both call sites, since the registry an adopter
sees sits in the bootstrap's staging directory, which the primitive does not
read — findings carry no entry, the result reports `attribution: "watermark"`
and echoes `.ductus/config.toml`'s `[migrations].last_applied` as the only
migration context available. At the bootstrap call site the host attributes
each finding against the staging registry itself
(`framework/bootstrap/ductus-procedure.md` §Pre-run Migrations, step 8; spec
071's task 20 corrected this paragraph, which had placed the bootstrap call
site in the `registry` mode). The two
render differently. Emitting a watermark-only finding in the shape of an
attributed one would be `QUAL-CLAIM-001` inside the check written to enforce
that principle.

**What it could not examine is reported, not dropped.** A referrer the primitive
could not read lands in `skipped` with its reason, never in a clean finding
count — a zero `findings-count` means *examined and found nothing* only when
`skipped-count` is zero, the same contract `check-artifacts` and
`derive-routing-candidates` already carry.

## Edge Cases

- **A converged adopter**: nothing is orphaned, so `findings` is empty and
  `skipped` is empty — a real clean result, distinguishable from an unexamined
  one.
- **A reference the adopter hand-edited to something valid**: resolves, so it is
  not reported. The check tests reachability, not conformance to a shipped form.
- **A path that is legitimately absent** — an optional artifact never
  scaffolded: reported, because the check cannot tell it from a break. A
  suppression list would be the declared input 027's scenario rules out.
  The one exception is a project file's parts directory named itself, which
  087's AC22 exempts: 087 defines its absence as a project file with no
  parts, so the check can tell it from a break, and the set is the runtime's
  one enumeration of parts directories, not a list an author keeps. So the
  `ductus:memory-routing` block's `.ductus/docs/agents/` is no finding in a
  project that has written no part, while a missing file under a parts
  directory still is.
- **A pinned referrer**: still reported. Pinning opts out of framework *writes*,
  not out of being told the file is broken.
- **The registry is present but unparseable**: `attribution: "watermark"`,
  indistinguishable from an absent registry. No `skipped` entry is recorded;
  in an adopter, where the bootstrap call site runs, the registry is never in
  the project tree, so that site always reads `watermark` (`ductus-procedure.md`
  Pre-run Migrations, step 8).
- **No `[migrations]` section at all** (an adopter who has never run a
  migration): `last-applied` is the empty string, meaning no migration has been
  applied, and never reads as a migration named "". An empty `migration` under
  `watermark` is not a migration named "" either: it means no registry was
  read, so none was asked which migration claims the path.

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

*None yet.*

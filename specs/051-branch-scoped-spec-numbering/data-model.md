# 051 — Branch-scoped spec numbering Data Model

The feature introduces one directory-name grammar, one parsed form, one frontmatter field, four new primitives, and argument/result additions to `create-feature` and `append-task`. No database is involved — the durable structures are on disk.

## Directory-name grammar

```text
feature-dir  := branch-scoped | sequential    ; branch-scoped tried first
sequential   := NNN "-" any                   ; NNN = three or more ASCII digits,
                                              ;   unpadded beyond three (no `0500-`)
branch-scoped:= identifier "." n "-" slug
identifier   := segment ("-" segment)*        ; excludes "." by construction
slug         := segment ("-" segment)*
segment      := [a-z0-9]+
n            := [1-9][0-9]*                   ; no leading zeros
any          := one or more characters        ; not held to the slug grammar
```

The parse splits `branch-scoped` on the **first** `.`. That is unambiguous because `identifier` cannot contain one: the operator's input is sanitized to `segment ("-" segment)*` before it is used, collapsing any `.` to a hyphen.

**A name that parses whole as `branch-scoped` is branch-scoped, and any other name is read as `sequential`, a `.` in its `any` included.** `042-support-node-1.5` is sequential 42. `043-oauth2.1-support`, which both productions read, is branch-scoped under the identifier `043-oauth2`: a tracker identifier such as `1111-PROJ` sanitizes to `1111-proj`, so `create-feature` writes `1111-proj.1-item-work`, the same shape, and a name alone cannot tell the two apart. The order keeps every name `create-feature` writes in the form it was written in, and so changes the reading of no branch-scoped name. A hand-made name outside the branch grammar whose identifier opens with digits, such as `1111-proj.0-x`, reads as sequential 1111 where it was dropped. A commit tag's word is read as a directory's name is, so `fix(022-mod.rs): …` names spec 22, as `fix(022-mod): …` does (`Template::tag`, `runtime/src/primitives/commit_tag.rs`). A legacy sequential name of that shape reads as staging, and `check-unfolded-specs` lists it, so it surfaces; a rename that breaks the shape, such as `043-oauth2-1-support`, is what makes it sequential (task 40's decision, the agent's recommendation, adopted by the operator, 2026-12-04).

**A name that may be a file's is read without the sequential reading of a `.`.** That covers a path's last component under the spec root, a link's segment that no `/` follows, and a tree entry that is no tree. Such a name is a feature only as `branch-scoped`, or as `sequential` when it holds no `.`, so a spec-root file such as `001-notes.md` is no spec (`parse_feature_leaf`). A dotted sequential directory is therefore seen wherever its name is known to be a directory's: a directory listing, a path or link that a `/` follows, a tree entry that is a tree. A directory-only link to one, `](../042-support-node-1.5)`, reads as a file's and derives no `dependencies:` edge. A link to its `spec.md` or with a trailing `/` does. **`BE-COMPAT-001`:** compatible, since no field, value or error is added, removed or retyped. For the same spec root, a dotted sequential directory is listed, resolved and attributed where it was dropped, and no name read before is read differently.

**Three digits is a minimum width, not a fixed one** — `create-feature` formats with `{number:03}`, which pads *up to* three and then keeps counting, so the 1000th spec is `1000-slug` and the predicate has to accept it or the formatter produces a name its own corpus reader cannot see. A run longer than three carrying a leading zero is rejected, so the name/number mapping stays injective: `0500-` is not a name the formatter emits, and accepting it would give `500` two spellings. This widened in `599f0ef8`, under this spec, alongside the matching amendment to constitution §numbering; the grammar block above did not follow it until the 2026-09-14 backfill pass.

**The two forms are held to different standards, deliberately.** The branch-scoped form is machine-generated end to end — `create-feature` sanitizes the identifier and derives the slug — so both halves are validated against the slug grammar. The sequential form's trailing slug is accepted as-is, exactly as it is today: that form predates the grammar's enforcement, and an adopter's spec root may hold a directory that would fail it. Tightening the rule there would make such a directory invisible to every corpus reader at once — a silent regression rather than a reported one — so the legacy form keeps the legacy leniency.

## Parsed form

```rust
enum FeatureForm {
    Sequential { number: u32 },
    BranchScoped { identifier: String, n: u32 },
}

fn parse_feature_dir(name: &str) -> Option<FeatureForm>;
```

Replaces the `is_feature_slug` / `feature_number` pair. `is_feature_slug(name)` becomes `parse_feature_dir(name).is_some()`. A caller wanting a sequential number matches on `Sequential`, so a branch-scoped directory can no longer yield one — which is what removes today's `1234.1-slug` → `123` misparse.

`parse_feature_leaf(name)` is the reading for a name that may be a file's, and `parse_feature_entry(entry)` applies one reading or the other to a tree entry by its kind.

## Frontmatter

One optional declared key on a branch-scoped spec:

```yaml
---
status: draft
dependencies: []
folds-into: 022-deterministic-runtime
---
```

| Key | Type | Presence | Written by | Read by |
| --- | --- | --- | --- | --- |
| `folds-into` | string — a sequential feature directory name, which may not exist in this branch | **Required** on a branch-scoped spec, absent on a sequential one | `create-feature` at creation; `rewrite-spec-links` on a rename | fold-back, `check-unfolded-specs`, `validate-frontmatter`, `dashboard` |

**Declared, not derived.** Unlike `dependencies:` and `references:`, nothing in the repository can derive this value — it records intent stated nowhere else. It survives every existing frontmatter writer because each splices only its own key rather than re-serializing the block.

**Validation — shape only.** `validate-frontmatter` reports a finding when `folds-into` is present and does not *parse* as a sequential feature name (`NNN-slug`), which forbids chaining one branch-scoped spec into another, or holds a path separator (`/`, `\`), whitespace or a control character, or ends in `:`, which the sequential form's `any` admits but which names no single directory or does not survive as an unquoted value: YAML reads `050-x #y` as `050-x`, and refuses `050-x: y` and `050-x:` (051's review of 2026-12-07; screening the two callers rather than narrowing the grammar, and refusing whitespace, were the agent's recommendation, adopted by the operator, 2026-12-07, and a trailing `:` was refused as the same class). It never checks that the named feature exists: the target normally lives on the upstream branch and is absent from the tree declaring it, so an unresolvable target is the expected state before a merge, not a defect. Existence is enforced at fold-back by `retire-feature`.

An absent key is never a finding on a *sequential* spec, which has no fold target by definition. A branch-scoped spec always carries one — creation refuses without it — so an absent key there means the spec was hand-edited, which is the supported way to make it stand on its own.

## Primitive argument and result shapes

### `create-feature` (extended)

| Field | Direction | Type | Notes |
| --- | --- | --- | --- |
| `branch-id` | in | optional string | Absent → sequential numbering, unchanged. Present → branch-scoped. |
| `fold-into` | in | string | Written to `folds-into:`. **Required** with `branch-id`, refused without it, and refused when it is not a sequential feature name or holds a path separator, whitespace or a control character, or ends in `:`. |
| `identifier` | out | optional string | The **sanitized** identifier actually used, so the caller can echo it before the directory exists. |
| `feature`, `path`, `created`, `template` | out | unchanged | `created: false` remains the already-exists domain outcome. |

### `rewrite-spec-links` (new)

| Field | Direction | Type | Notes |
| --- | --- | --- | --- |
| `from` | in | string | The retiring or renamed feature directory name. |
| `to` | in | string | The fold target — a feature, optionally with a scenario slug. |
| `rewritten` | out | list of `{path, count}` | Files re-pointed, as `ductus rewrite-spec-links --help` describes. |
| `refused` | out | list of paths | Files whose rewrite was refused because each changed after the sweep read it (*The write guard*); never also in `rewritten`. Non-empty means the sweep did not complete. |
| `examined` | out | integer | Files scanned (`ductus rewrite-spec-links --help`). |
| `skipped` | out | list of `{path, reason}` | Referrers and other files left as they are, with the reasons `ductus rewrite-spec-links --help` gives. A read that stops the run is an error with no result, so it is never listed here. |
| `kept-tails` | out | list of `{path, line, reference}` | References re-pointed whose kept tail names a file the fold did not write, or a `scenarios/` tail the retiring directory does not hold (never listed on that account once the directory is gone), as `ductus rewrite-spec-links --help` defines. |
| `mentions` | out | list of `{path, line}` | Lines of the examined files that still name the retiring directory, as `ductus rewrite-spec-links --help` defines. Only the examined files are searched. |

Each list, `refused` included, holds at most one entry per file, per reference, or per line, under the spec root and in the five referrers, so it is bounded by the project's own tree rather than by history (022 `plan.md`'s `BE-PAYLOAD-001` statement); past `[artifacts] read-size-bytes` `refused` moves to the lists file with the others, its `refused-count` staying inline.

### `retire-feature` (new)

| Field | Direction | Type | Notes |
| --- | --- | --- | --- |
| `feature` | in | string | Must parse as `BranchScoped`, unless `allow-sequential` (below). |
| `fold-target` | in | string | Must be a feature directory holding a `spec.md`; refusal when it is not is what prevents stranding content. |
| `retired` | out | boolean | The already-gone outcome. |

Refusals, `allow-sequential` and the already-gone outcome are in `ductus retire-feature --help`.

> **Post-completion note (052 — Spec consolidation):** the `feature` row above is no longer the whole rule. `retire-feature` gained an `allow-sequential` argument, off by default, so the sequential refusal is **gated rather than absolute**: `/{project}:consolidate` passes it after naming both specs and confirming the content loss, and nothing else does. `/{project}:fold` — this spec's only caller — does not pass it and has no argument that would, so the refusal behaves here exactly as the row describes. The `fold-target` row is unchanged and applies to both callers.

### `invalidate-review` (new)

| Field | Direction | Type | Notes |
| --- | --- | --- | --- |
| `feature` | in | string | The **upstream** spec whose recorded review no longer describes it — not the branch-scoped one being retired. |
| `invalidated` | out | boolean | `false` is the domain outcome for a spec recording no current review: already in this state, so a re-run converges. |
| `path` | out | string | Repo-relative spec path, present either way. |
| `previous-last-run` | out | optional string | The `last-run` that was cleared, verbatim: an ISO-8601 UTC date-time with `Z` (RFC 3339), as the review record's schema states, so the caller can say *what* it invalidated. |

What invalidation resets and keeps, waivers included, is in `ductus invalidate-review --help`. A `review.md` that changed after the call read it fails the call with the `changed-since-read` error (*The write guard*).

It exists because a review is owed when the scope holds code (spec 081), and also when the spec has no review record or one that holds `done` until a review runs (`compute-review-scope`'s `review-owed`), so a fold-back that routes only artifacts into the upstream spec leaves none owed on the diff alone and the spec would return to `done` on a review that never saw the code the fold brought with it. The fold knows what the diff cannot see, so it invalidates the record, which owes one, rather than leaving the gate to infer it.

### `append-task` (extended)

| Field | Direction | Type | Notes |
| --- | --- | --- | --- |
| `appended` | out | boolean | `false` is the dedup domain outcome, when `append-task` writes nothing (`ductus append-task --help`); read the result, not the exit status. |

Reported separately from `created` because the two answer different questions — `created` is about the *file*, `appended` about the *task*. This is what lets an interrupted fold be completed by re-running it rather than doubling the upstream spec's task list.

### `check-unfolded-specs` (new)

| Field | Direction | Type | Notes |
| --- | --- | --- | --- |
| `unfolded` | out | list of `{feature, identifier, folds-into, status}` | `folds-into` null when the spec declares none. One entry per branch-scoped directory, so the list is bounded by the project's tree (022 `plan.md`'s `BE-PAYLOAD-001` statement). |
| `examined` | out | integer | Directories scanned. |

## The write guard

`invalidate-review` and `rewrite-spec-links` are read-modify-writes, so each guards the window between its read and its rename (`BE-TXN-002`) with the shared compare before persist, `ReadSnapshot` in `runtime/src/primitives/mod.rs`: a file changed since it was read is **refused, never forced**, left as the other writer made it (a `write-review`, an editor), and the operator re-runs. Its strategy, lock order, bounds and residual are `specs/022-deterministic-runtime/plan.md` §Compare before persist; the guard is shared with the prune primitives (041 task 27). What a refusal reports:

- **`invalidate-review`** — one file: the call fails with the `changed-since-read` operational error naming `review.md`, and nothing is written. `/{project}:fold` runs the step again, which reads the record as it now is.
- **`rewrite-spec-links`** — a sweep reads every referrer and every spec-root file before it writes the first, so each file's window spans the whole sweep. A file that changed in between goes in `refused`, is not counted `rewritten`, and the sweep goes on to the rest; its `mentions` are read from the file as the sweep read it, since the other writer's version is not re-read. Any other write error still stops the sweep. A non-zero `refused-count` is the sweep not having finished (the count is inline in both forms; past the read size the list moves to the lists file): `/{project}:fold` and `/{project}:consolidate` stop before `retire-feature` and run the sweep again, which reads each refused file as it now is and re-points what still names the directory, so the retry converges. The `kept-tails` of the files a first run wrote are not listed again, since nothing in them names the directory any more.

| Code | Condition |
| --- | --- |
| `changed-since-read` | `invalidate-review`'s `review.md` changed between its read and its write: nothing is written and the other writer's change stands; the fold runs the step again |

`rewrite-spec-links` reports its refusals in `refused` and raises no error for one. **`BE-COMPAT-001`:** breaking, as 041's prune applies were — two new result fields, `refused` and `refused-count`, on `rewrite-spec-links`, and a new error where `invalidate-review` used to write.

## Notes

- Every count field above exists so an empty result reads as "examined and found nothing" rather than "nothing was examined" — the same distinction `derive-routing-candidates` draws with `sources-examined` / `skipped`.
- No structure here is shared with another spec's data model, so there is no cross-spec structural conflict to reconcile.

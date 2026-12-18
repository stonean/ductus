# 066 — Audit Records and the Completion Gate Data Model

The argument and result shapes of the primitives that write a spec's audit records and gate its completion. They live in `runtime/src/schema/primitives.rs` as Rust types with kebab-case `serde` derives, and their JSON is the stable host contract, under the conventions [022's data model](../022-deterministic-runtime/data-model.md) states for every primitive: the protocol envelope, the severity tiers, and its closing notes on paths, timestamps and shas. The records' frontmatter fields are the constitution's (§text-first-artifacts, Audit records); `review.md`'s body and waiver record are [020's](../020-code-review/data-model.md), and the `dispositions:` and `decisions:` shapes are [058's](../058-findings-route-at-discovery/data-model.md).

## `compute-review-scope` — the review's diff base and scope

Args:

```json
{ "feature": "042-widget", "since": null }
```

Result, inline and past the read size:

```json
{
  "diff-base": "<sha>",
  "base-source": "reopen",
  "head": "<sha>",
  "review-owed": true,
  "owed-at": "before-done",
  "form": "inline",
  "scope-count": 2,
  "modified-since-count": 2,
  "plan-affected-count": 1,
  "deleted-count": 1,
  "excluded-count": 0,
  "commits-examined": 3,
  "commits-unclaimed": 1,
  "ownership": "examined",
  "scope": ["runtime/src/primitives/read_spec.rs", "specs/042-widget/data-model.md"],
  "modified-since": ["specs/042-widget/data-model.md", "specs/042-widget/research.md"],
  "plan-affected": ["runtime/src/primitives/read_spec.rs"],
  "deleted": ["specs/042-widget/research.md"],
  "excluded": []
}
```

```json
{
  "diff-base": "<sha>",
  "base-source": "reopen",
  "head": "<sha>",
  "review-owed": true,
  "owed-at": "before-done",
  "form": "file",
  "scope-count": 1056,
  "modified-since-count": 1049,
  "plan-affected-count": 12,
  "deleted-count": 3,
  "excluded-count": 0,
  "commits-examined": 214,
  "commits-unclaimed": 9,
  "ownership": "examined",
  "lists-file": ".ductus/results/compute-review-scope/042-widget/<sha256>.json"
}
```

`diff-base` and `base-source` are as `ductus compute-review-scope --help` states (where the window starts, and what can move it); a supplied `since` is the full sha its reference peels to (`resolve_base`), with no parent walk, and changes only where the window starts. `modified-since` is every file changed between `diff-base` and the working tree inside the project directory — committed, staged, unstaged and untracked but not ignored — named from the project root and sorted. `plan-affected` is every path the first cell of a plan `## Affected Files` table row names: its first backticked span, and each later one holding no whitespace and starting with none of `-`, `/` and `§`; a first cell with no backticked span contributes its whole text, stray backticks trimmed (`parse_affected_files`, `runtime/src/primitives/mod.rs`). `deleted` is the `modified-since` paths a review cannot read in the project (the tree reports not found, or a parent that is now a file, or the path leaves the project through a link, the link entry itself included, which is never probed; a path present but unreadable, as under a directory with no search permission, is not deleted and stays in `scope`), `excluded` those the scope rule leaves out, and `scope` what `compute-review-scope`'s rule keeps of `modified-since`, with what that rule adds wherever the window starts, and on a first review `plan-affected` and each file a commit attributed to the spec changed that is still on disk and inside the project (spec 086, AC6), with a `plan-affected` entry left out when it is in `deleted` or `excluded`, and a file a commit attributed to the spec held in `scope` even from `excluded` (`hold_in_scope`) unless it is gone from disk or leaves the project; `deleted` holds `modified-since` paths alone, so a first review's `scope` still holds a `plan-affected` entry that is absent from disk or outside the project and was never in `modified-since` (`first_review_reads`, `runtime/src/primitives/compute_review_scope.rs`) (scenarios `review-base-includes-the-transition-commit`, `review-scope-includes-uncommitted-work`, `review-scope-union`, `review-scope-reads-every-cell-path-and-sets-deleted-files-apart`).

`head` is the commit the scope's committed part was resolved against, `HEAD` when the call ran. It is the `reviewed-against` a review whose passes read this scope passes to `write-review`, so a commit landing after it cannot join the record's window unread (scenario `a-commit-after-the-scope-was-resolved-refuses-the-write`).

`criteria-owing` (scenario `criteria-are-verified-in-review`) names each acceptance criterion that keeps a review owed whatever the scope holds: one `spec.md` holds unticked, or one ticked whose digest (`criterion_verdicts::digest`) the record's `criteria-verdicts` does not hold, by label, `#{index}` for one with none, in body order. The record is the working tree's, as for the rest of `review-owed`, and one without `criteria-verdicts` holds no verdict. A ticked, labelled criterion a mechanical sweep alone changed keeps its verdict (`135308b3`): its text at the commit finishing the newest run that read the scope (`last_review_commit`) has its digest among the verdicts, its text on disk is its text at `HEAD`, and the window between those commits' sweep index respells the one into the other (`SweepIndex::respells`, §drift-prevention's rule). Whatever cannot vouch for it owes a review: a criterion with no label, no such run or a held one, a history cut short, an unreadable tree, `spec.md` or diff, and an edit on disk. The pair is read over the whole window, so the exemption holds while at least two files there changed by that substitution alone. It costs one more history walk, two blob reads and one markdown diff, only when a ticked criterion's digest is not among the verdicts. A non-empty list makes `review-owed` true, and `check-review-gate`'s `review-owed` block names it beside the paths. `criteria-owing` and `criteria-owing-count` are absent when no criterion owes a review, so such a spec's result is the one it got before. A `spec.md` that cannot be read fails the call.

`owed-at` (084's scenario `review-owed-on-a-done-spec`) says when the review `review-owed` names runs, present exactly when it is `true` and inline in either form: `before-done` for a spec whose `spec.md` on disk is not `done`; on a `done` spec, `next-reopening` when its owing criteria alone owe the review, and `now` when a path or a re-enabled rule or rule file owes it (spec 025, AC23) or the record is absent or holds what only a review clears (`owed_at`, `runtime/src/primitives/compute_review_scope.rs`). `review-owed` keeps its value, so the gate and `/{project}:review` read it as before.

`commits-examined` and `commits-unclaimed` ([083](../083-commit-attribution/spec.md)) count the commits the window's walk visited and those of them that left a path they changed in the project to no spec, so one whose every path a plan or its tag gives a spec is not counted (083's AC17 and AC27). A clean merge is examined and never unclaimed. The count measures attribution: the paths such a commit leaves to no spec are in `excluded`, for the project record's review. Both are inline in either form, and absent when there is no window, an empty `diff-base`. `write-review` states them in the `## Summary` it renders.

`ownership` and `ownership-reason` (spec 086, AC6) are present on a first review, a spec whose record at `HEAD` names no finished run (no run, or a run that stopped early, recording a skipped pass or a budget stop; the agent's recommendation, applied under the operator's delegation, 2026-12-07), and on a later review a re-enabled rule or rule file makes read the spec's code (spec 025, AC23): `examined` when the spec's plan and the whole of `HEAD`'s history were read, so the files its attributed commits changed joined the scope, and `not-examined` with `ownership-reason`, as in a shallow clone, when the scope holds the plan's entries without them. Both are inline in either form, and absent on any other later review.

`unreadable` and `unreadable-count` (083's AC31) name each path the window, a fold, or the ownership a first review or a re-enable reads gives the spec that its review owes and cannot read: one whose name is not UTF-8, by its lossy spelling, and of a commit a spec directory whose name is not UTF-8 claims, one outside the spec's own. None is in `scope`. Each keeps `review-owed` true, among the paths `check-review-gate` names, until a review's committed record moves the window past it, and `write-review` names it in the `## Summary`. Both are absent when none; past the read size the list moves to the lists file, and the file form grows by the inline count, 21 bytes for one digit.

`re-enabled` (spec 025, AC23) names what the record at `HEAD` names disabled, its `disabled-rules` and `disabled-rule-files`, that the configuration judges again since: `rule-files`, `rules`, a rule of a re-enabled file counted under the file, and `paths`, the code entries the scope holds for the re-enable alone, empty on a first review. On a later review the spec's code joins `scope` as a first review reads it, the spec's own artifacts left out. A non-empty set makes `review-owed` true whatever the window holds, `check-review-gate`'s review-owed block names each rule and file, and every `performReview` request carries the block. `reason` names a read that failed: a record predating `disabled-rule-files` reads its files from the configuration at its `reviewed-against`, and names none when the repository lacks that commit or that configuration does not parse. The block is absent when nothing is judged again and every read succeeded; `ductus compute-review-scope --help` states the rest.

**Size** (scenario `scope-results-have-a-bounded-size`). The lists are inline, `form: "inline"`, while the result's compact JSON is at most `[artifacts] read-size-bytes`, 50,000 bytes by default; a result exactly at it fits. Past it, `form` is `"file"`, no list is inline, and `lists-file` names, from the project root, a file holding `diff-base`, the lists and the `re-enabled` block whole as pretty-printed JSON, one entry per line, under `.ductus/results/compute-review-scope/{feature}/` and named by the sha256 of its bytes, so a concurrent call never reads another's lists. The stated maximum is that setting, or, below it, the file form's own size, which no list enlarges: on a later review 451 bytes of compact JSON with two 40-character shas, `diff-base` and `head`, the longest `base-source`, `reopen-past-partial-review`, `review-owed` `false`, and one digit for each count, the two commit counts among them, plus the feature directory's name and each count digit past the first, and 24 bytes more while a criterion owes a review: `criteria-owing-count` and its first digit, less the byte `review-owed` loses when a criterion makes it `true` (measured on 2026-11-23 with the release binary built at `385e3fbe`, as the compact file-form result for a five-character feature directory with one criterion owing and with none: `reopen-past-partial-review` 480 and 456 bytes, its record holding nothing only a review clears, so `review-owed` is `false` in the second). `owed-at` adds its own bytes whenever `review-owed` is `true`: 24 as `before-done`, 27 as `next-reopening` and 16 as `now` (measured on 2026-11-29 with the release binary built from 084's task 34, as the compact file-form result for a five-character feature directory with the field and without it: 489 and 465 bytes at `last-review` below `done`, 492 and 465 at `last-review` on a `done` spec, 505 and 489 at `reached-done` with no record). A first review, whose record names no finished run, adds `ownership`, over any `base-source`, `reopen-past-partial-review` included after a run that stopped early: 23 bytes as `examined`, and as `not-examined` 49 bytes and `ownership-reason`'s own, 101 for a shallow clone's (measured on 2026-11-27 with the `ductus compute-review-scope` CLI built from spec 086's `019618e4`, on the same shapes, `review-owed` `true`: `uncommitted-transition` 499 and 474 bytes, and `reopen` 483 and 458, examined; `reopen` 585 with no criterion owing, not examined; the binary built at `63817dcb`, before `ownership`, gives 476, 451, 460 and 435 on the same fixtures). The counts are inline in both forms, so a zero `scope-count`, never an absent list, is an empty scope. Spec 081's two counts add 48 bytes at zero (533 against 485 in `runtime/tests/mcp.rs`' first review, 2026-12-03); 084's data model holds them. `.ductus/results/` ignores itself (a `.gitignore` of `*`), so no list file enters a scope, and a write removes the same feature's list files older than 24 hours, the named constant `STALE_AFTER` in `runtime/src/primitives/bounded_lists.rs`. A malformed read size halts the call, as it halts every reader of the setting, and a list file that cannot be written fails it. `write-review` derives `scope` from the unbounded lists, and `ductus exec` reads the lists back from the list file at the `compute-review-scope` step, halting there with `lists-file-unreadable` when it cannot, so `performReview`'s request names every in-scope file the runtime could read, whole: with its content while the request fits the read size, past it by its `path` alone, and past it still in the lists file the request names (spec 080; 022's data model §`performReview`).

## `process-waivers` — classify recorded waivers before the write

Args:

```json
{
  "feature": "042-widget",
  "fired": [{ "rule": "BE-INPUT-001", "file": "src/api.rs" }],
  "skipped-passes": []
}
```

Result:

```json
{
  "form": "inline",
  "applied-count": 1,
  "expired-count": 0,
  "retained-count": 0,
  "dropped-count": 0,
  "notices-count": 0,
  "applied": [{ "rule": "BE-INPUT-001", "file": "src/api.rs", "reason": "validated upstream" }],
  "expired": [],
  "retained": [],
  "dropped": [],
  "notices": []
}
```

Reads the `waivers` list in `review.md`'s frontmatter and classifies each anchor against the passes' findings, `fired` one entry per finding with its `site` and `line-range`: each `(rule, file, site)` anchor a waiver's `anchors` lists, and each `(rule, file)` path a departure waiver's `file` lists, which covers every site (scenario `process-waivers-file-lists`; 020's AC19). **applied**: the file exists and the rule still fires at the anchor, no more often than its `covers`. **expired**: it does not, more findings fire there than it covers, or the anchor names no site and is not a departure waiver's, recorded before sites; `write-review` drops that anchor on the next write, and the waiver with its last anchor. A departure waiver's anchor also expires on every run, a restricted one included, once the spec's `## Applicable Rules` no longer decides it (spec 073). **retained**: it did not fire, but the run was dimension-restricted (`skipped-passes` non-empty) or nothing read the file (`process-waivers`' description says when), so it is left untouched — a partial run never prunes. **dropped** (spec 086): on a spec's record and a run with no `skipped-passes` and no `since`, a waiver that did not fire, on a file still on disk that the run's scope does not hold and that does not belong to the spec, no plan entry naming it and no commit attributed to the spec having changed it; the host passes it to `write-review` with the expired anchors, which drops it. One whose ownership could not be examined is retained, its notice naming why. `ownership` is `examined` or `not-examined`, with `ownership-reason`, and both are absent when no anchor reached that test; `unreadable` names each file the walk found the spec owns whose name is not UTF-8, which no anchor can name (083's AC31). `notices` carries the `waiver expired` / `waiver dropped` / `waiver retained` / `malformed waiver` / `duplicate waiver` lines in entry order, each stored value printed flattened to one line (scenario `process-waivers-notices-flatten-stored-text`). On the CLI `fired` is `--fired-json FILE`, as the primitive's description states.

**`BE-COMPAT-001`:** breaking within major version zero, as 020's plan classifies 020's AC19 change: an anchor recorded before sites, or past its count, now expires where it applied; `site` and `line-range` on `fired`, `anchors` and `covers` are additive. 086's drop is breaking within major version zero too, since an anchor it used to retain is now dropped; `dropped`, `dropped-count`, `ownership` and `ownership-reason` are additive.

**Size** ([073](../073-decided-rule-departures-are-recorded/data-model.md), `8f07204b`). The result is bounded as `process-decisions`' is: `form` and the five counts are inline in both forms, and past `[artifacts] read-size-bytes` none of the five lists is inline and `lists-file` names a file under `.ductus/results/process-waivers/{feature}/` holding all five whole, with `unreadable` beside them when the result names a path no reader can open (083's AC31). 073's data model states the rest.

## `process-decisions` — classify stored decisions before dispositions

Args:

```json
{ "feature": "042-widget", "record": "analysis",
  "fired": ["grounding — plan.md cites a missing path"], "restricted": false }
```

Result:

```json
{ "form": "inline", "matched-count": 1, "expired-count": 0, "retained-count": 0, "lapsed-count": 0, "dropped-count": 0, "notices-count": 0,
  "matched": [{ "key": "grounding — plan.md cites a missing path", "outcome": "deferred", "target": "specs/042-widget/tasks.md", "task": "3" }],
  "expired": [], "retained": [], "lapsed": [], "dropped": [], "notices": [] }
```

Classifies stored deferred and waived decisions against this run's finding keys, before the host gives any disposition, so a settled finding is counted under its stored outcome rather than decided again: matched, expired, retained, lapsed, dropped and dedup are as `ductus process-decisions --help` states, a deferral lapsing when the pipeline work it names is complete (a task's every checkbox checked, a spec `done`, and the description's other cases). A decision is dropped (spec 086) as a waiver is in `process-waivers`, on a run neither `restricted` nor given `since`, and the host passes it to the writer in `expired-decisions`; `ownership`, `ownership-reason` and `unreadable` are as there. The drop is breaking within major version zero (`BE-COMPAT-001`), since a decision it used to retain is now dropped, and its four fields are additive. A malformed entry or a repeated key produces a notice; the primitive prunes nothing. On the CLI `fired` is `--fired-json FILE`, as the description states, and each key is compared in the flattened single-line form the writers store. Read-only but for a list file; a `decisions:` list that does not parse is an error, never an empty result.

**Size** (scenario `process-decisions-results-have-a-bounded-size`). The result is bounded as `compute-review-scope`'s is (its **Size**): past `[artifacts] read-size-bytes`, `form` is `"file"`, none of the six lists is inline, and `lists-file` names a file under `.ductus/results/process-decisions/{feature}/` holding `matched`, `expired`, `retained`, `lapsed`, `dropped` and `notices` whole, with `unreadable` beside them when the result names a path no reader can open (083's AC31). Each list's count is inline in both forms, so a zero count, never an absent list, is an empty list. The file form's own size is 243 bytes of compact JSON plus the feature directory's name, each count digit past the first, and `ownership` with its reason when a decision reached that test (measured with the `ductus process-decisions` CLI on a one-spec fixture forced to the file form, 2026-11-26). A retained decision asks nothing of the host, so it is never inline (`fdc6d3c1`): whenever one is retained, that file is written in either form, holding the lists whole with each retained decision's own notice under `retained-notices`, and `notices` carries one line per reason a decision was retained, the scope that could not be read on its own line, in place of a line per decision.

## `write-review` — observations and the review's denominator

The finding, waiver and scope arguments are 020's. This section adds the observations and the `examined` / `scope` pair.

Args (the added half only):

```json
{ "observations": [{ "text": "perf: the config file is re-read on every primitive call", "path": "runtime/src/schema/paths.rs",
  "disposition": { "outcome": "deferred", "target": "specs/022-deterministic-runtime/tasks.md", "work-item": "PROJ-1234" } }],
  "decided-by": "dev@example.com", "examined": 38 }
```

Result (the added half only):

```json
{ "observations": 1, "dispositions": { "fixed": 0, "deferred": 1, "waived": 0, "undispositioned": 0 }, "examined": 38, "scope": 46,
  "excluded": 4, "unread-count": 0, "decisions": 2 }
```

`excluded`, `unread-count` and `decisions` are the written record's (scenario `a-write-result-states-what-it-wrote`): the count its `excluded` field holds, the entries of its `unread`, absent when the run stated none, and the entries of its `decisions:` after the write, so a caller sees a decision the write dropped without reading `review.md` back.

An **observation** is something the reviewer judged real that maps to no loaded rule, so it cannot be a finding. `path` is optional. `text` must be non-empty, and `text`, `path` and `decision-key` must each be one line, since an observation renders as one list item and a decided one's line becomes its decision key; a newline or control character in any of them is refused before anything is written. Observations never enter `must-violations` / `should-violations` / `low-confidence`, never affect `blocking`, and never change the exit code; they render in their own `## Observations` report section, after `## Waived findings` and before `## Skipped passes`, which emits `*None.*` when empty. The report frontmatter carries no `observations:` key.

An observation's disposition and its recording are as `ductus write-review --help` states. `performReview`'s response carries an optional `observations` array, accumulated across passes as `findings` is; each entry carries `text` and `path` alone, so an exec run records every observation undispositioned (required by spec [017 — Derive, Don't Ask](../017-derive-dont-ask/spec.md) AC25).

**`scope` is derived and `examined` is claimed.** `scope` is resolved by the primitive through `compute-review-scope` against the run's own `diff-base`, so no caller can shrink the subject to match what it read; `examined` is the caller's count of in-scope files the passes actually read, which only the host knows. Both are written to `review.md`'s frontmatter; an unstated `examined` is recorded as absent, never as zero. Nothing reads the pair; a person reads it at the completion gate (scenario `a-review-states-what-it-read`).

**`unread` names what the passes did not read** (spec 081). It lists the scope entries the passes did not read, as `compute-review-scope` returns them: `[]` when they read every entry, and absent when the run states nothing, which is not *read everything*. `write-review` refuses an entry the run's scope does not hold. `compute-review-scope` reads it: each entry joins the spec's next scope, and a record the gate holds moves the next window's start only when the list is empty (spec 079). The credit 081 drew from it for a commit naming no spec went with spec 084.

**An outcome on a file outside the scope is refused** (spec 086, AC1). `write-review` refuses, writing nothing, each `findings[].file` and each `observations[].path`, less its `:line` suffix, that the run's scope does not hold: a scope entry, or a file a plan entry among the entries names, so a first review holding a plan's pattern accepts a finding on a file the pattern names. The error names the argument, `findings[{idx}].file` or `observations[{idx}].path`, and the file. An observation naming no file is not refused, and a criterion's verdict names none. An empty `diff-base` resolves no entry, so every anchored outcome is refused there, the reason saying to pass the diff base `compute-review-scope` returned. The project record's write (spec 084) refuses the same way. A departure entry's scope is unchanged: it is resolved from the run's `diff-base` as `--since`, without what the record the window starts at hands on, so a finding on such a path stays counted, unwaived.

**A commit after the scope's head refuses the write** (scenario `a-commit-after-the-scope-was-resolved-refuses-the-write`). `reviewed-against` is `compute-review-scope`'s `head` for the scope the passes read. When `HEAD` has moved past it, `write-review` walks the commits after it and refuses, writing nothing, while one of them changed a path its derived scope holds. The refusal's size is bounded whatever moved (`BE-PAYLOAD-001`): it names how many scope paths moved, the first three, each with up to three of the commits that changed it as a short sha and a subject cut at 72 characters, then how many paths more, and `git log --relative --name-only --format= {reviewed-against}..HEAD`, the command that lists each path every later commit changed, project-relative, a superset of the moved paths the refusal counts, read against the scope. The run then re-runs `compute-review-scope`, reads each moved path and each path the new scope adds, or lists it in `unread`, and writes with the new `head`, since a moved path the scope already held is not added by the re-run. A commit that changed no scope path refuses nothing. A `reviewed-against` naming no commit, or one `HEAD` does not descend from, is refused as an argument error. A spec never `in-progress` has an empty `diff-base`, derives no scope and is not checked: no path in an empty scope can move, and a record whose `diff-base` names no commit states no window.

**Size** (scenario `freshness-results-have-a-bounded-size`). `analyze-freshness.paths` holds the artifacts whose digest differs from the analysis's, sorted, and each recorded digest key no longer on disk, and its maximum is `[artifacts] read-size-bytes` (50,000 bytes by default) for the result: past it, `form` is `"file"`, a `stale` `analyze-freshness` carries no `paths` key, and `lists-file` names a file under `.ductus/results/write-review/{feature}/` whose `analyze-stale-paths` key holds every path. With no `feature`, the project record's review (spec 084), that directory is `project`, as it is for `process-waivers` and `process-decisions`. `analyze-stale-paths-count` is inline in both forms, zero unless the state is `stale`, so a stale state with no `paths` and a count above zero is a moved list, never a short one.

**The criteria step's verdicts** (scenario `criteria-are-verified-in-review`). `criteria` carries one verdict per criterion the run judged, `{ "label": "AC3", "met": false, "note": "…" }`, or `{ "index": 2, "met": true }` for a criterion with no label, `index` being the 0-based body-order position `read-spec` lists; exactly one of `label` and `index` names it. The primitive reads the criteria from `spec.md` and writes four record fields: `criteria-judged` and `criteria-met`, counts; `criteria-not-met`, each not-met criterion's label (`#{index}` for one with none), omitted when empty; and `criteria-verdicts`, one `{ label, digest }` per met criterion, `label` omitted for one with none and `digest` the lowercase-hex sha256 of its text with its tick and `AC{n}:` label removed (`criterion_verdicts::digest`), `[]` when none was met. A not-met verdict sets `blocking`. The result carries the three counts, `criteria-judged`, `criteria-met` and `criteria-not-met`. A run passing no `criteria` writes none of it, and the report gains its `## Acceptance criteria` section, after `## Deferred findings`, only when it passes them. A verdict addressing no criterion, both or neither of `label` and `index`, a second verdict on one criterion, and a note spanning lines are refused before anything is written. `invalidate-review` drops the four fields with the run's other outcomes.

**The fix-round loop** adds the `fix-rounds` argument and the six record fields `write-review` derives from it, defined in [078's data model](../078-review-fix-rounds-are-re-read-within-a-bound/data-model.md) (scenario `the-fix-round-loop-is-recorded-and-gated`). `invalidate-review` drops the six with the run's other fields: a round waiver names a round of that run.

**What the run had disabled** (spec 025, AC11 and AC23). `write-review` refuses, writing nothing, a finding whose `rule` is disabled, by its own `[[review.disabled-rules]]` entry or because entries disable every file defining it, naming `findings[{idx}].rule`. A spec's record names what its run had disabled, derived from the configuration and never taken from the caller, each list sorted: `disabled-rule-files` on every such record, `[]` when none, since its absence marks a record written before the field, and `disabled-rules` only when non-empty. A run that recorded a skipped pass or a budget stop, or whose `unread` names a code entry of its scope while `compute-review-scope`'s `re-enabled` owes a review, records the union of these sets and those the record at `HEAD` names, so it never clears that review; the record at `HEAD`, since at a fix-round loop's last write the record on disk is the run's own first write. When that record predates the field and the configuration at its `reviewed-against` cannot be read, the earlier set is unknown, so the union names only what the run judged under and the report's Summary says so. The project record carries neither field, and every other primitive that rewrites `review.md`'s frontmatter keeps both as they stand.

**The write is guarded** (`BE-TXN-002`). `write-review` takes a snapshot of `review.md` before any helper reads the `waivers:` and `decisions:` it keeps, and renames the regenerated record over it only while the file still holds those bytes, a first run's absent file included. When another writer changed, created or removed `review.md` since, the call fails with `changed-since-read` naming the path, writes nothing and leaves that writer's record; the operator re-runs the write from the same argument files, which reads the record again (`BE-TXN-004`). The guard is 041's, `ReadSnapshot` (041's data model, *The write guard*), and its lock and bounds are `specs/022-deterministic-runtime/plan.md` §Compare before persist. A writer that does not go through the guard can still land between the re-read and the rename.

## `write-analysis` — record that analyze ran

Args:

```json
{
  "feature": "042-widget", "analyzed-at": "2026-09-06T14:00:00Z",
  "analyzed-against": "abc123", "hard-fail": 0, "blocking-findings": 0,
  "advisory": 8,
  "unexamined-by-reason": [["not-a-live-claim", 79], ["root-absent", 26]],
  "judged-rules": ["BE-LOG-002", "QUAL-CLAIM-001"],
  "rule-verdicts": { "QUAL-CLAIM-001": { "verdict": "finding", "tier": "must", "at": "spec.md#Acceptance Criteria", "message": "..." }, "BE-COMPAT-001": { "verdict": "waived" } },
  "findings": [{ "tier": "advisory", "family": "link-adjacent-drift",
    "message": "...", "path": "specs/042-widget/spec.md",
    "disposition": { "outcome": "waived", "reason": "..." } }],
  "decided-by": "dev@example.com"
}
```

Result:

```json
{ "spec-path": "specs/042-widget/spec.md", "blocking": false, "unexamined": 105, "replaced": true,
  "hard-fail": 0, "blocking-findings": 0, "advisory": 8,
  "contradictions": [{ "rule": "BE-LOG-002", "earlier": "not-fired", "at": "plan.md#Observability", "message": "...", "counted": false }], "contradictions-count": 1, "form": "inline",
  "waived": [{ "rule": "BE-COMPAT-001", "tier": "must", "reason": "...", "decided-by": "dev@example.com", "decided-at": "2026-11-12T18:04:11Z", "cited": "..." }], "waived-count": 1,
  "dispositions": { "fixed": 0, "deferred": 0, "waived": 1, "undispositioned": 7 } }
```

Writes `specs/{feature}/analysis.md`; its writes, refusals and the derivation of `dispositions:` are as `ductus write-analysis --help` states. The result's `hard-fail`, `blocking-findings` and `advisory` are the tier counts the record holds, the first two net of the live findings a deferral releases, so they can differ from the counts passed (scenario `a-write-result-states-what-it-wrote`). Each finding arrives with its tier, which is why `tier` is required: a waiver on a hard-fail or blocking finding is refused. Two more refusals read `tier` and `path` (067's AC6, which owns them): a live hard-fail or blocking finding whose `path` is a design subject of the spec (`spec.md`, `plan.md`, `data-model.md` or a scenario, repo-relative or relative to the feature directory) is refused when its deferral `target` is that spec's own `tasks.md`, and refused when recorded undispositioned at a design subject that a finding recorded `live: false` also cites, which is how the arguments show that a fix of the run edited it; a record with no such finding is accepted, and `ductus exec`, which itemizes no fixed finding, is never refused. Each deferred or waived finding is stored under `decisions:`, keyed `{family} — {message}` or by the `decision-key` the host matched it to.

**Derived, never accepted:**

- `blocking` — from `hard-fail` and `blocking-findings`.
- `unexamined` — summed from `unexamined-by-reason`, so the total and its parts cannot disagree: a caller-supplied total with no breakdown is recorded under `unclassified` beside the reasons the writer derives itself (082), and only a run with neither records a bare zero.
- Two reasons the writer adds to `unexamined-by-reason` itself: `constitution-unresolved`, one per registered shared constitution that did not resolve (spec 055), and `constitution-registry-unreadable` when the `[constitutions]` registry will not parse. Each is an unexamined input rather than a skipped target, so neither is in the table below, and each counts toward `unexamined`.
- The rule assessments, by [082's data model](../082-rule-assessments-converge-across-runs/data-model.md): `rule-verdicts` (each verdict `addressed`, `finding` or, since [073 — Decided rule departures are recorded](../073-decided-rule-departures-are-recorded/spec.md), `waived`, a rule the spec departs from, which the writer completes from the departure entry, counts into no tier and lists in the body's `## Waived rules` section and the result's `waived` and `waived-count`), `unjudged-rules`, `rule-digest` and `section-digest`; and, by [088's data model](../088-rule-judgments-cost-only-what-changed/data-model.md), `rules-judged` and `rules-carried`, the rules the run judged and the stored verdicts it carried, written on every write. The writer reads every rule file in the rule-file directory itself, so a caller cannot shorten the set it owes a verdict for. `unjudged-rules` is every assessable rule the run neither judged (`judged-rules`, or a `rule-verdicts` key) nor reused from the prior record, a verdict current as 082's data model states, among them a rule owed a judgment against changed sections that the run did not judge; its count is added to `rule-assessments-not-checked`, so the total cannot contradict the list. Each current prior verdict the run did not judge is carried forward, and one for a rule no loaded file defines is dropped. An `addressed` verdict whose `cite` (`<path>#<Heading>`, a design subject and a heading it holds) does not resolve is recorded unjudged, never as `addressed`. The write is refused when a verdict names no loaded rule, a `finding` has no message, a `finding`'s tier is one its rule's Statement cannot fail in (a rule carrying both MUST and SHOULD can fail in either), or a tier's supplied count is below the number of `finding` verdicts that stored that tier, the tier the finding was counted in. `contradictions` lists each rule judged a finding over text its earlier not-fired or `addressed` verdict judged, with `counted` saying whether the finding also counts in its tier, as 082's data model states: advisory, rendered in the body's `## Contradictions` section, and bounded in the result as a lists file past the read size, its count inline; `waived` is bounded the same way.
- `disabled-rules` — the rules `[[review.disabled-rules]]` stood down for the run, sorted, absent when none, from the derivation every reader of the entries shares (spec 025, AC19); a verdict naming one is refused, and its stored verdict dropped.
- `analyzed-digest` / `analyzed-unreadable` — taken by the primitive from the feature directory through the same function `check-review-gate` recomputes them with; a subject that exists but could not be read is recorded in `analyzed-unreadable` rather than digested as empty. `write-review` derives `reviewed-digest` / `reviewed-unreadable` the same way over the narrower contract set; only `compute-review-scope` reads them (spec 081).

**`unexamined-by-reason` is what makes `unexamined` actionable**, because the reasons split into classes calling for opposite responses:

| class | reasons | response |
| --- | --- | --- |
| excluded by construction | `not-a-live-claim`, `ships-to-adopter`, `root-absent`, `never-existed`, `gitignored`, `status-gated`, `anchor-target-unjudgeable` | none; the exclusion is correct |
| could not be read | `target-missing`, `target-unparseable`, `no-readable-state`, `outside-project`, `referrer-unreadable`, `anchor-target-unreadable`, `rule-citations-not-checked`, `rule-not-installed`, `rule-assessments-not-checked`, `rule-file-unreadable`, `unclassified`, `references-not-checked`, `applicable-rules-not-checked`, `grounding-not-checked`, `integrity-not-checked`, `decision-reasons-not-checked` | a real gap in what the run saw |
| the spec's own artifact | `artifact-unreadable` | **blocking at `done`**, where it is a finding, never a skip |

The first four `could not be read` reasons are `check-artifacts` skips. The rest are gaps no check decided on: `anchor-target-unreadable` counts the `§` references `resolve-anchor` could not judge because a document their line names could not be read or a registered constitution did not resolve, and `anchor-target-unjudgeable`, its excluded-by-construction twin, those naming only absent documents or matching nothing beside a file that is not markdown (067's `shared-constitution-references-are-judged`); `referrer-unreadable` counts the referrers `check-orphaned-references` reports in `skipped`; `rule-citations-not-checked` counts the spec's citations when `check-rule-ids` read no rule file (`examined: 0`), recorded unexamined rather than missing; `rule-not-installed` counts the spec's citations of a shipped rule whose file the project never installed (`check-rule-ids`' `not-installed`), known and no finding, unexamined because no rule text was loaded (spec 033); `rule-assessments-not-checked` counts the loaded rules steps 11 and 12 did not ask about — a rule with no Verification, or whose Statement carries no RFC 2119 keyword to take a tier from — and, on the exec path, a step that loaded no rule at all or whose prose names no MUST or SHOULD tier, and on either path each assessable rule the run judged no verdict for and reused none (`unjudged-rules`, spec 082); `rule-file-unreadable` counts the rule files steps 11 and 12 could not read, whose rules could not even be counted (spec 060); `unclassified` holds an `unexamined` total step 21 passed with no `unexamined-by-reason`, which `write-analysis` records under it beside the reasons it derives (spec 082); and `references-not-checked`, `applicable-rules-not-checked`, `grounding-not-checked`, `integrity-not-checked` and `decision-reasons-not-checked` are `/{project}:analyze` steps 13–15, host prose the exec walker no-ops, recorded once each on every exec run (`integrity-not-checked` is the part of step 15 judging §Spec integrity and §Plan consistency's semantic items, and `decision-reasons-not-checked` its Decision reasons check, beside `grounding-not-checked`, its other part; spec 067). The exec walker tallies every one of these. On the interactive path the host records `referrer-unreadable` and `rule-citations-not-checked`, and records `rule-file-unreadable` and `rule-assessments-not-checked` for a rule file it could not read or a rule it could not place in either tier, while the writer adds the unjudged rules to the second and the files it could not read to the first, once beside the host's count; the exec path's per-step count and steps 13–15's reasons do not arise there, since the host runs those steps itself.

`artifact-unreadable` is the one reason that escalates: below `done` it is a skipped target, and at `done` it is a blocking finding counted in `blocking-findings`, so the gate holds the spec. The reason set is closed: `write-analysis` refuses a reason outside the table's three classes before it writes anything, from one runtime list (`UNEXAMINED_REASONS`) a test holds equal to the table, and the map is omitted when empty.

**The subject depends on the spec's status when the record is written.** `criterion-path-existence` and `body-path-existence`, the sources of most skipped targets, examine `in-progress` and `done` specs and record a `status-gated` skip at any other status ([067's `status-gated-families-are-not-silent`](../067-analyze-and-audit-checks/scenarios/status-gated-families-are-not-silent.md)), and other families still condition on status, so a record written at one status describes a different subject than the same spec at another. Write the record last, after the status is settled.

**The write is guarded** (`BE-TXN-002`). `write-analysis` takes a snapshot of `analysis.md` before any helper reads the `decisions:` and the still-current rule verdicts it keeps, and renames the regenerated record over it only while the file still holds those bytes, a first run's absent file included. When another writer changed, created or removed `analysis.md` since, the call fails with `changed-since-read` naming the path, writes nothing and leaves that writer's record; the operator re-runs the write from the same argument files, which reads the record again (`BE-TXN-004`). The guard is 041's, `ReadSnapshot` (041's data model, *The write guard*), and its lock and bounds are `specs/022-deterministic-runtime/plan.md` §Compare before persist. A writer that does not go through the guard can still land between the re-read and the rename.

## `check-review-gate` — evaluate implement's pre-done review gate

Args:

```json
{ "feature": "042-widget" }
```

Result:

```json
{
  "passed": false,
  "blocked-by": "must-violations",
  "message": "blocked: spec has 3 MUST violation(s) — see specs/042-widget/review.md",
  "guidance": "Resolve the violations and re-run /ductus:review, run /ductus:review --waive <rule-id> --reason \"...\" for each waivable finding, or defer each to pipeline work on another spec (/ductus:review --defer <rule-id> --target <path>), whose gate then holds it.",
  "violations": []
}
```

The deterministic surface behind `/ductus:implement`'s completion gate. `ductus check-review-gate --help` is canonical for what each check tests, in what order, and what it says; `blocked-by` names the first that fails. The check numbers are cited as "Gate check N" by `runtime/src/primitives/check_review_gate.rs` and by this data model, so they stay: 0 `already-done`; 1 `markdown-lint`; 2 `spec-open-questions` (AC7), then `scenario-open-questions`, then `unchecked-task`, then `unticked-criterion` (`c3ff0a51`: only a review ticks a criterion, so the gate judges none and blocks while one stands unticked); 3 `undischarged-cross-spec-impact` (**Cross-spec impact** below); 4 `not-reviewed` or `record-unreadable`, and 5 `must-violations`; 6 unassigned; 7 `record-predates-dispositions`; 8 `undispositioned-findings`; 9 `fix-round-loop-open`, then `fix-round-not-re-read`; 10 `review-owed`; 11 `not-analyzed` or `analyze-record-unreadable`, and 12 `analyze-findings`; 13 `analyze-stale` (**Record freshness** below), then `unjudged-rules`; 14 and 15 are 7 and 8 again for `analysis.md`.

- **Check 0** is ordered first so a completed spec is never held against a lint violation introduced after it closed, or against the freshness checks its own completing `set-status` disturbs (scenario `a-done-spec-has-no-transition-to-gate`).
- **Check 2's** questions are counted by `read-spec`'s parser, the body's ahead of the scenarios', the more upstream defect, and no record, deferral or waiver releases one (AC7); the scenarios' come from its collector ([046 — Scenario open-question visibility](../046-scenario-open-question-visibility/spec.md)); `unchecked-task` is spec 079's.
- **Check 6** is unassigned, the numbers staying fixed because `check_review_gate.rs` and this data model cite them: a review is owed for code alone (check 10), and a changed scenario or data model owes an analysis (check 13).
- **Check 8** never reads `dispositions.undispositioned`, which does not split by tier, so an undecided advisory finding or observation does not hold it. For a record the runtime writes, only a SHOULD neither waived nor released by its deferral reaches it, each other count blocking earlier; the sum keeps them as a guard against a hand-edited record. The wire name predates the narrowing (scenario `only-gating-findings-hold-done`).
- **Checks 9 and 10** are spec 079's, and 9's second half spec 078's: the message and the fields are in [078's data model](../078-review-fix-rounds-are-re-read-within-a-bound/data-model.md) (scenario `the-fix-round-loop-is-recorded-and-gated`).
- **Check 10** also holds a spec whose last review ran with a rule or rule file the configuration judges again since, its message naming each, until a review's record is committed (spec 025, AC23).
- **Checks 11 to 15** come after every review check because the pipeline is `review → analyze → done`, and an advisory analyze finding never blocks (scenario `write-analysis-and-the-second-gate`). Check 13's `unjudged-rules` is spec 082's.

The analyze half's staleness check follows its presence and failure checks: those say a record is missing or failing, it says a passing record is out of date. Every review check comes before every analyze check, since `review.md` is one of an analysis's subjects, so an analysis run ahead of a review the spec owes is stale when that review writes (spec 079). **No check reads `folds-into`**: a pending fold never holds `done` ([051](../051-branch-scoped-spec-numbering/spec.md), scenario `a-pending-fold-never-holds-done`).

`message` is the canonical blocked text with the adopter's `[host] project` command namespace substituted; `guidance` carries the resolve, waive or defer follow-up on `must-violations` and the scenario-targeted-clarify pointer on `scenario-open-questions`. A blocked gate is a domain outcome, as `ductus check-review-gate --help` states. An unreadable scenario contributes no questions and never blocks; `read-spec` and `check-artifacts` report it, so not blocking and not reporting stay separate obligations.

### Cross-spec impact

`cross-spec-impact:` is a hand-authored list of feature slugs a spec owes a change to under §cross-spec-impact ([050](../050-constitution/spec.md), scenario `a-declared-cross-spec-impact-gates-done`). `cross-spec-impact` in the result is a per-entry list:

| state | meaning |
| --- | --- |
| `discharged` | the named spec links back to the declaring spec, from its own body or from a scenario under it |
| `undischarged` | the named spec exists and carries no such link |
| `target-missing` | the entry names no feature directory — reported, never treated as discharged |
| `self-reference` | the entry names the declaring spec, which cannot owe itself a change |
| `outside-project` | the named spec's directory, `spec.md`, `scenarios/` or a scenario is a symbolic link that resolves outside the project, or a scenario's name is not UTF-8 and so has no spelling to contain: reported with the link or that reason in the entry's `detail`, never read, and holding `done` as `undischarged` does, since nothing proved a back-link (`BE-INPUT-004`) |

**Discharge is the reciprocal link, not the key's removal**, read with `derive-dependencies`' matcher over the **pointer** scope rather than the edge scope, which drops blockquoted lines — a signpost on a `done` spec is written as a blockquote, and the edge scope would hide it. The list is populated on a pass and on this check's own block, and empty when the key is absent or empty and when any other check blocked, earlier or later; `blocked-by` tells them apart. There is no `--fix`: which section of the affected spec carries the signpost is the routing judgment `/{project}:amend` puts to the operator. Each path the check reads is contained before it is probed, listed or opened (spec 022 plan §Path arguments, *Paths drawn from committed text*), so a file outside the project never decides the verdict; an entry's `detail` is present only in this state. A missing target blocks here, where an owed fold never blocks at all (scenario `the-cross-spec-impact-gate`).

### Record freshness

The gate's one staleness check, the analyze record's, is `analyze_subjects::freshness_of`, returning `RecordFreshness` (`never-run` / `current` / `stale` / `undeterminable`). The review's digest is the same computation over a narrower subject set, and no gate check compares it (spec 081); `compute-review-scope` does, to put each contract it says changed in the scope of a review that runs.

| record | subject set | digest field |
| --- | --- | --- |
| `review.md` | `scenarios/*.md`, `data-model.md` | `reviewed-digest` |
| `analysis.md` | every `.md` under the feature — `review.md` and `spec.md` included, `spec.md` digested with each acceptance criterion's checkbox normalized to unticked, the criteria `mark-criterion` can flip (scenario `checkbox-state-is-outside-the-analysis-digest`), `tasks.md` digested less each checked task's prose but its heading, a marker per box, a marker for its `Done when` line, each line holding a line-number citation and its scenario pointers, a record digesting it whole still current while its text is (079's task 57), `analysis.md` itself **excluded**; on a `done` spec the comparison also ignores an in-place edit to `plan.md` or `tasks.md`, which the digest still records, and still counts a deleted one (scenario `a-done-specs-plan-edit-leaves-its-analysis-current`) | `analyzed-digest` |

`review.md` and `spec.md` are the review's output and a body it does not judge, so counting them would stale every review; both are analyze's inputs, so excluding them there would exempt the edits that most often invalidate an analysis. `analysis.md` is excluded from its own set because the record is written after its subjects are read.

**Size** (scenario `freshness-results-have-a-bounded-size`). On an `analyze-stale` block, the result's `analyze-stale-paths` lists every changed or vanished subject, sorted, while `message` shows its first three and `(+N more)`. The result is bounded as `check-review-gate`'s lists are: past `[artifacts] read-size-bytes`, `form` is `"file"`, `analyze-stale-paths` is absent, and `lists-file` holds it beside `violations` and `cross-spec-impact`. `analyze-stale-paths-count` is inline in both forms and zero off that block.

**The comparison is of content, not commits**: each record carries a per-path sha256 of what its run read from the working tree. `reviewed-against` and `analyzed-against` are provenance, never the staleness basis. Each is read for the mechanical-sweep exemption of a rename sweep or a line-number strip, whose candidates are reported rather than dropped when a tree is unavailable, or when the working tree differs from the `HEAD` blob in what the digest covers, line endings and `spec.md`'s criterion ticks aside, since the exemption reads committed trees (scenarios `the-committed-tree-horizon`, `review-staleness-on-done-specs`). `analyzed-against` is also the commit whose copy of a changed rule file stands in for the text a stored verdict's rule was judged against, when it digests as the record's `rule-digest` entry says (spec 088). `reviewed-against` is also the end of the review record's window, `diff-base` to `reviewed-against`, where `compute-review-scope` starts the next window of a record the gate holds (spec 079), and so the head of the scope the passes read, which `write-review` guards (above). **A record with no digest is `undeterminable`** — not current, not stale, not a sha-diff fallback — and does not block, so a passing gate still carries `guidance` naming an analyze record it could not judge; a review record with no digest names no changed contract to `compute-review-scope`. `reviewed-digest` is an `Option` because a spec with no scenarios and no data model records an **empty** digest, which is current; `spec.md` is always an analyze subject, so an empty analyze digest cannot occur.

## `diff-cross-spec` — implement's cross-spec impact surface

Args:

```json
{ "feature": "042-widget" }
```

Result:

```json
{
  "window-base": "b39f2727dc6939ad145ede1830205e0d122075d3",
  "current-head": "550c8ddc33e6895da0ce6c81fa6f6e2c42049e9f",
  "cross-spec-paths": ["specs/007-sibling/spec.md"],
  "form": "inline",
  "cross-spec-count": 1
}
```

The filter behind `/ductus:implement`'s per-task summary and completion gate. `window-base`, `cross-spec-paths` and `cross-spec-count` are as `ductus diff-cross-spec --help` states, and so are `unreadable` and `unreadable-count`, each such path whose name is not UTF-8 by its lossy spelling, absent when none (083's AC31), and so is `guidance`, present only when the window cannot be read, no commit touching the spec directory or the history cut short, so that empty lists there read as an impact that cannot be known, never as none. The working-tree diff is why the per-task summary, which fires before the task's commit, sees the run's uncommitted sibling edits. The result is bounded as `compute-review-scope`'s is (its **Size**): past `[artifacts] read-size-bytes`, `form` is `"file"`, `cross-spec-paths` is absent, and `lists-file` names a file under `.ductus/results/diff-cross-spec/{feature}/` holding it whole; the file form's own size is 269 bytes of compact JSON plus the feature directory's name and each count digit past the first. Read-only but for that file.

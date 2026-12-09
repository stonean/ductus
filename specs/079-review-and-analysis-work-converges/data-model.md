# 079 — Review and analysis work converges Data Model

What this spec adds to records and results. A primitive's behavior is canonical in its compiled description (AC9), so this file holds only the fields a record stores or a caller reads, and the constants.

## `review.md` frontmatter

| Field | Type | Written when | Read by |
| --- | --- | --- | --- |
| `fix-rounds-open` | `true`, or absent | Every `write-review` of a run with a fix-round loop but the last, which omits it | `check-review-gate` blocks while it is present |
| `excluded` | integer | Every write, counting the paths left out of scope | The record's Summary; the body lists each path (`ductus write-review --help`) |
| `contract-breaks` | integer | Every write, counting observations marked `contract-break` that the run did not fix | The measurement, as a gating finding left by that run |
| `open-findings` | list of paths, or absent | Each write leaving one open: each counted violation's file, and each broken contract's or real bug's that the run did not fix, a person did not waive and no deferral releases | `compute-review-scope` from the record at `HEAD` and from a held record the window starts at, and `check-review-gate`, which blocks on a listed break or bug |

An absent field means an older record or a `ductus exec` run, which has no loop; neither blocks. A run's two writes carry the same `reviewed-at`, so its `last-run` is one value. In `decisions:`, `decided-by: rule` marks a disposition AC34's rule decided, any other value names a person, `contract-break: true` marks a decision on a broken contract, so a later run matching it still counts and lists the break, the file its key names when the run passes no path, unless it is in `expired-decisions`, and `real-bug: true` marks one on a real bug, which a later run lists the same way (AC34).

## `compute-review-scope` result

| Field | Type | Meaning |
| --- | --- | --- |
| `base-source` | as `ductus compute-review-scope --help` lists them | Where the window starts, `held-review` at a held record's `reviewed-against` and `reopen-past-partial-review` at the reopen because every run recorded did not read its scope (AC5); spec 084 added `reached-done` |
| `excluded`, `excluded-count` | list of paths, integer | As `ductus compute-review-scope --help` states; the list joins the bounded lists |
| `review-owed` | boolean | As `ductus compute-review-scope --help` states: a scenario or data-model edit owes an analysis alone; true with no review record naming a run |

`modified-since` keeps its meaning, every path changed since the base, so `scope` plus `excluded` plus `deleted` accounts for it, apart from a plan entry and a file the spec's commits changed on a first review (spec 086), a path the last record, or a held record the window starts at, lists as open, an entry the last record, or the record the window starts at, lists in `unread`, a contract its digest says changed and what a fold brings, which need not have changed in the window.

## `check-review-gate` result

`blocked-by` gains `fix-round-loop-open`, while `fix-rounds-open` is present; `review-owed`, ahead of every analyze value, whose `message` names what changed or was left open; and `unchecked-task`, after `scenario-open-questions`, whose `message` names the count and the first few boxes.

## `write-review` arguments

| Argument | Type | Meaning |
| --- | --- | --- |
| `loop-open` | boolean, MCP and CLI | as `ductus write-review --help` states |
| `fix-rounds[].excluded` | list of paths | as `ductus write-review --help` states |
| `observations[].contract-break` | boolean | as `ductus write-review --help` states |
| `observations[].real-bug` | boolean | as `ductus write-review --help` states (AC34) |
| `observations[].disposition.by-rule` | boolean | as `ductus write-review --help` states |
| `new-waivers` | list of `rule` and `reason` | One `waivers:` entry each, as `ductus write-review --help` states. A run's two writes pass it alike |

`write-analysis` takes `by-rule` on a finding's disposition the same way. Both refuse on an unchecked box in `tasks.md` outside a task this run's own deferral names (by `refuse_while_tasks_are_open`, which counts boxes by `describe_unchecked`'s test), and `write-review` also on an empty scope (by `empty-scope`, an empty `diff-base` or a window holding only the run's own record) over an earlier record counting a finding, which a run's own earlier write is not, and on a `diff-base` no scope can be derived from, as `ductus write-review --help` and `ductus write-analysis --help` state.

## `brief-re-read` result and `round.toml`

`paths`, `exempt` and `excluded` and the round's `kind` are as `ductus brief-re-read --help` states; `exempt` and `excluded` are new lists, bounded as `paths` is.

## `diff-cross-spec` result

`window-base` replaces `first-commit`; it and `cross-spec-paths` are as `ductus diff-cross-spec --help` states. `derive-boundary` keeps its own `first-commit`.

## `measure-reopenings` (new primitive)

Arguments: `since` (an RFC 3339 UTC timestamp, `2026-10-01T00:00:00Z`, or a date, `2026-10-01`, read as that day's UTC midnight and compared with the closing commit's author date; otherwise a ref; default the last `REOPENING_WINDOW_DAYS` days from UTC midnight), and `at` (a ref; default `HEAD`).

| Result field | Type | Meaning |
| --- | --- | --- |
| `state` | `measured`, `shallow-history` or `nothing-to-compare` | A distinct value for each case the count cannot speak to |
| `since` | string | The window's start as applied: the timestamp or date as given, a `YYYY-MM-DD` UTC date by default, or a ref's full sha |
| `reopenings` | list | Each closed reopening: `feature`, `start`, `end`, `reviews`, `analyses`, `over-bound`, `held-owed-work`, whether a commit inside it that touched the spec's directory left its `tasks.md` holding an unchecked box or its `spec.md` an unticked criterion (spec 084), `decisions-by-person`, the decisions and waivers a person recorded at a run, a decision another spec's record already held with its key and outcome being that record's, and `run-decisions`, that count per run as `record`, `last-run` (the record's RFC 3339 UTC timestamp), `decisions-by-person` and `records-unread`, absent at zero: the other specs' records the carry check could not read, whose decisions then count as new. A decision naming no key is never carried. A second run is judged by the previous record of the same kind in that reopening |
| `not-counted` | list | Each closed reopening that cannot be counted: `feature`, `start` when a pass shows, `end`, `reason` (`no-recorded-run`, `record-unparseable`, or `no-in-progress-commit` for a status reaching `done` from another, as a squashed reopening does), and `held-owed-work` as on a reopening, absent on `no-in-progress-commit`, which has no pass to read and is not judged |
| `waiting` | list of features | `in-progress` specs with no unchecked task at the commit measured |
| `over-bound-count`, `not-counted-count`, `never-owed-count`, `waiting-count`, `closed-count`, `runs` | integers | The counts `dashboard` carries for `/{project}:status`; `closed-count` holds both lists, `runs` only `reopenings`, and `never-owed-count` the closed reopenings, counted or not, whose `held-owed-work` is false |

The lists are bounded as `compute-review-scope`'s are. `dashboard` carries the same counts, `never-owed-count` among them, and `since` in a `reopenings` block, whose `state` may also be `not-measured`, with a `reason`, when the measurement failed, so `/{project}:status` still renders.

## `rewrite-decision` (new primitive)

Each argument and field is as `ductus rewrite-decision --help` states.

| Argument | Type |
| --- | --- |
| `feature` | string, exclusive with `project` |
| `project` | boolean, the record `{specs-root}/review.md` |
| `key` | string |
| `from-decided-at` | string |
| `disposition` | `write-review`'s observation `disposition`; on the CLI `--disposition-json FILE` |
| `real-bug` | boolean |
| `decided-by` | string |

| Result field | Type |
| --- | --- |
| `path` | string |
| `before` | the entry as stored: `key`, `outcome`, its companion, `covers`, `contract-break`, `real-bug`, `decided-at`, `decided-by`, each absent when the entry holds none |
| `after` | the entry written, the same fields; absent for `fixed` |
| `removed-count` | integer |
| `open-finding` | string, absent when none |
| `closed-finding` | string, absent when none: the file a real bug's waiver takes out of `open-findings` |

## Constants

| Constant | Value | Home |
| --- | --- | --- |
| `REOPENING_RUN_BOUND` | 1 review and 1 analysis, a second after a gating finding, a run cut off with its open mark, or one recording a skipped pass or a budget stop | `runtime/src/primitives/measure_reopenings.rs` |
| `REOPENING_WINDOW_DAYS` | 30 | `runtime/src/primitives/measure_reopenings.rs` |

AC20's sample of 10 is verified once, through `measure-reopenings --since`, so it is a criterion and not a constant.

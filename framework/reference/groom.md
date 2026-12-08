# groom — reference

The routing decision per item stays the same decision tree; the sections below carry the full detail.

**Where a named section lives.** A section named below with no heading here is in the command file, `groom.md`, with the numbered steps this file cites; a command routing through **§Groom decision tree** reads that section without `groom.md`, so it names only headings here and constitution markers. A bare `§name` is a heading here or a constitution marker; one with another file's path on its line is a heading there, unless it is a constitution marker.

## Groom decision tree

For each item, walk the steps in order; the first matching step names the route.

`/{project}:implement` walks this same tree to route a **finding**, as `/{project}:review` and `/{project}:analyze` do for a gating finding's deferral (§brownfield-inbox, Finding dispositions); their other findings follow the rule in those commands. Two branches read differently for a finding, because the inbox is not a disposition: where an item would be left in the inbox, a finding is deferred to a new spec created through `/{project}:specify`'s procedure or waived with its reason; and a finding against a rule file the project does not own — managed by `/ductus` and not pinned — is waived with that reason, since the next update overwrites any amendment, unless it is gating, which `write-analysis` refuses to waive, so it is deferred to a task on the spec in hand. A finding's route names its disposition — the chore route fixes it, a route to pipeline work defers it, the not-actionable route waives it — while an inbox item's `discard` route keeps its name: an inbox item is not a finding (§brownfield-inbox, Finding dispositions).

**Step 1: Is this a cross-cutting concern with no covering rule?** (route: `rule`)

- Apply the four-indicator promotion checklist (§rules in `.ductus/constitution.md`): cross-cutting, citable, governance-recognized category, generalizable wording. If the item qualifies, recommend promoting it to a rule.
- If a loaded rule file already covers the domain (e.g., `specs/rules/security-backend.md` for an authentication concern, `specs/rules/configuration-cross.md` for an env-var concern), recommend the user amend the relevant rule file directly — note that local edits to rule files are overwritten by `/ductus` unless the file is pinned in `.ductus/config.toml`, so amendments belong upstream in the framework rather than in adopting projects.
- If no rule file covers the domain, creating a new rule file is its own feature spec (out of `/{project}:groom`'s scope). Leave the item in the inbox unmodified — every subsequent groom pass walks every unmigrated item, including this one, so it stays surfaced. Ask the user whether to skip and continue.
- If the item is feature-specific rather than cross-cutting, fall through to Step 2.

**Step 2: Does a spec exist for this behavior?** (route: `spec`, no matched feature)

- Search `specs/` for a feature directory that covers this area, starting from the candidates `derive-routing-candidates` returned where the command derived them, as `/{project}:groom` and `/{project}:specify` do, rather than searching spec bodies through the shell. The one exception is an item no candidate matches: a slug list that matches nothing says nothing of what the bodies cover, so whether to search them as well is the model's call (§grounding). The candidates are advisory: whether one covers the item is the routing judgment.
- **Ownership is evidenced by a plan claiming the code, never by a name.** A spec's name, or a task already filed in it, is no evidence that it owns the code an item names; a plan whose Affected Files claim the path is, though only that its spec changed the path, so the judgment above still decides. A path the derivation reports in `unclaimed-paths` is code no spec's plan changed: route it to a new spec through `/{project}:specify`'s procedure or, for a finding, to an external work item, never to the nearest-named spec.
- If no spec exists — recommend creating one via `/{project}:specify`. Ask the user whether to create the spec now or skip this item. (If the item is a chore rather than a feature gap — see Step 4 — it never needs a spec; do it in this pass and remove it.)

**Step 3: Is the spec ambiguous or incomplete?** (route: `spec`, matched feature)

- If the existing spec does not cover the reported behavior clearly — recommend updating the spec directly. Offer to help update the spec section. When the spec edit is confirmed, **set the session target** to this feature (see **Setting the session target**).
- **The edit writes no open question into a spec above `draft`**, the one status that tolerates one (§spec-lifecycle): the edge into `draft` is `/{project}:amend`'s alone, and a `done` spec takes a question only as a scenario or a criterion, as `/{project}:amend` rejects one there. Route an undecided item as a scenario, whose Open Questions hold the decision (the `discard` note below), or a requirement gap as a criterion, which reopens a `done` spec once `check-owed-work` reports it unticked; on a `clarified`, `planned` or `in-progress` spec, `/{project}:amend`'s question route may record it on the spec instead, taking that edge.

**Step 4: Spec is clear — durable requirement, or a chore?** (route: `scenario` or `chore`)

- The spec covers the area, so there is no rule, missing-spec, or spec-edit gap. Now decide what the item *is* (§bug-handling, durability test):
  - **A durable behavioral requirement** (route: `scenario`) — a new behavior, edge case, or contract the spec covers at a high level but does not yet describe in detail. Create a scenario inline under the matching spec's `scenarios/` directory using the `specs/templates/scenario.md` template, then append a task to the spec's `tasks.md` referencing the new scenario. **If the matched spec's status is `done`, reopen it `done → in-progress`** as part of the same routing action (see **Reopening a `done` spec**), so a follow-on `/{project}:implement` finds an actionable target instead of gate-failing on a `done` spec; a spec already in `draft`, `clarified`, `planned`, or `in-progress` is left unchanged. After the scenario and task are written and any reopen is applied, **set the session target** to this feature plus the new scenario (see **Setting the session target**).
  - **A chore** (route: `chore`) — project maintenance (lint or formatting cleanup, dependency cleanup, repo hygiene, a standalone refactor) that adds no durable requirement. It is **not** spec material: do not create a rule, spec, or scenario, and do not append it to any `tasks.md` — spec tasks are feature work derived from a plan, not standalone chores. Do it **in this pass** and remove the bullet — §bug-handling is explicit that a chore spawns no rule, spec or scenario and, once done, is removed because it is resolved, not carried. The project's lint/format/test tooling covers the common cases. Leave the item in place **only** when the fix proves blocked or turns out not to be mechanical, and say which; that exception is the whole of it, and a chore parked for any other reason is re-read and re-routed on every subsequent grooming pass while the inbox stops reflecting real backlog.

An item that is not actionable or already resolved takes the `discard` route: remove it from `specs/inbox.md` with no other write. An item **blocked on an external event** — one whose premise cannot be evaluated until something outside the project changes — counts as not actionable, so it is discarded rather than left in place carrying a hold note; the inbox has no hold state. An item that is merely *undecided* is actionable: it routes to a scenario under its covering spec, and the decision lives in that scenario's Open Questions.

## Inbox upkeep

A chore is fixed in the grooming pass rather than parked, and an item blocked on an external event is discarded rather than held, both per **Groom decision tree** above.

- **Remove an inbox item by matching its own text, never by position.** The removal primitive matches the bullet's text by equality, because line numbers computed up front shift the moment the first removal lands, and a positional batch deletes unrelated items while every call succeeds. Extract each item's line and strip its checkbox rather than retyping the text, assert the match is unique, and read the diff of removed bullets against what you intended. Never drive a by-position edit over any list that shrinks as you walk it.

## Setting the session target

When an item routes to an existing spec, set the session target to that spec as part of the routing, so the operator's next command (`/{project}:amend`, `/{project}:implement`) needs no manual `/{project}:target`:

- **Spec edit (Step 3)** — target the matched feature: write `feature` and `path` (the repo-relative `specs/{feature}` directory).
- **Scenario creation (Step 4)** — target the matched feature **plus the new scenario**: write `feature`, `path`, `scenario` (the new scenario slug), and `scenario-path` (`specs/{feature}/scenarios/{slug}.md`) — the same target shape `/{project}:amend`'s scenario route writes.
- **Rule items (Step 1), new-spec items (Step 2 → `/{project}:specify`), chores, and discards** set **no** target — a rule file and a chore have no single spec home, and `/{project}:specify` already targets the spec it creates.

Write the target the way every session-target write does. The `write-session` primitive performs the write: it sets this process's own target when the process has a session identity, and the shared default `.ductus/session.toml` in every case, preserving the default's `cli-config-dir` (§concurrent-features) — except a default that does not parse, which the write replaces and reports under `unreadable`, its `cli-config-dir` lost with it. Display what the write reports: any `notices` it delivered, the `peers` — each other session on this feature, with its scenario when it has one and when it last used its target, since this write is when the writing session is told who shares its feature (§concurrent-features) — and any `expired` or `unreadable` session.

Across a multi-item run, each spec-routed item performs this write, so the session target follows the current item and ends pointing at the most recently groomed spec.

## Reopening a `done` spec

When a Step 4 scenario is created under a matched spec whose status is `done`, reopen it `done → in-progress` as part of the same routing action, once `check-owed-work` reports the task step 5 of the Instructions appended — §spec-lifecycle makes a `done` spec `in-progress` exactly while it owes work, the same reopen `/{project}:amend`'s scenario route performs. The new scenario carries an unimplemented task, so leaving the spec `done` would make the follow-on `/{project}:implement` gate-fail; the reopen keeps status and on-disk content consistent.

- **Only from `done`.** A matched spec in `draft`, `clarified`, `planned`, or `in-progress` is left unchanged — groom never advances or otherwise moves a non-`done` status.
- **Guarded.** Confirm the on-disk status is still `done` immediately before writing; if it has changed since the match (a concurrent edit), surface the discrepancy rather than blindly overwriting — guarding the reopen against a lost concurrent update the way every status back-edge does. The `set-status` primitive's `from: done` argument enforces this guard.
- **No separate prompt, but the reopen is named.** When the matched spec is `done`, the per-item routing confirmation names the reopen alongside the scenario and target (see step 3 of the Instructions), so that single confirmation is the consent for the reopen and the operator approves the `done → in-progress` change before it happens — no separate prompt is added. The completion summary also names any spec reopened, so the status change is surfaced both before (at the confirmation) and after (in the summary).
- **The spec-edit route decides from the spec's state.** A spec edit reopens a `done` spec only when it leaves an unticked criterion or an unchecked box, and that is known only once the edit is written, so the routing confirmation cannot name it: step 7 of the Instructions reads `check-owed-work` after the write and asks before it reopens. An edit that leaves neither, to prose or a corrected criterion's text, leaves the spec `done`.

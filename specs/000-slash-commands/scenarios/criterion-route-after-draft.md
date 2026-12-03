---
section: "Command Set"
---

# Criterion-route-after-draft

## Context

Acceptance criteria are the surface `/{project}:review`'s criteria step verifies semantically — it judges each one and marks it at verification time, and `/{project}:implement`'s completion gate holds `done` while one stands unticked. A criterion that does not exist is a behavior no review checks, so a spec can pass its gate on a list that omits work the spec actually shipped.

Criteria are authored at `/{project}:specify` and refined at `/{project}:clarify`. Before `/{project}:amend` gained the criterion route this scenario specifies, no command wrote one after that:

- `/{project}:clarify` updates criteria (it verifies each is concrete and testable, rewrites vague ones, and flags missing ones) but gates on `draft`. On an `in-progress` spec with zero open questions it stops with "already `in-progress`".
- `/{project}:amend`'s two routes wrote a question or a scenario plus its task, and its Scope Boundaries stated that no other artifact contents were modified.
- `/{project}:plan` gates on `clarified`, so a spec on the reopen cycle fails it.

The state that needs the write is ordinary: a follow-on scenario lands on a reopened spec, its behavior is implemented, and nothing at criteria level verifies it. The workaround is a direct `spec.md` body edit — the same shape as the `append-task`-by-hand workaround that `023-govern-refinement`'s `extend-existing-scenario-task` scenario exists to remove, and the same shape as the gap `046-scenario-open-question-visibility` closed: a reachable pipeline state with no command routing out of it.

The direct edit is legitimate on a non-`done` spec (no back-edge is owed), so this is not a correctness hole. It is a surface hole: the pipeline's own answer to "how do I record this?" is "edit the file yourself", which is the answer the command surface exists to replace.

## Behavior

- A command route exists for adding an acceptance criterion to a spec past `draft`, without reverting the spec to `draft` to reach it.
- The route does not require the spec to carry an open question, and does not manufacture one to unlock a back-edge.
- A criterion added this way lands unchecked. Marking it is `/{project}:review`'s criteria step's job, at verification time — a route that wrote it pre-checked would assert a verification that never ran.
- On a `done` spec the route takes the owed-code back-edge, reopening the spec once `check-owed-work` reports the new criterion; or, when the input corrects a ticked criterion the owner confirms the code bears out, it corrects that criterion's text in place and reopens nothing (spec 084). It does not silently edit a `done` spec's body.
- A criterion that replaces an existing one deletes it in the same write. The route names each existing criterion the draft would contradict, the owner says which, if any, it replaces, and the replaced criterion is never kept ticked, struck through or annotated as superseded, since `next-criterion` keeps its label retired. Each reference to that label in a live artifact is rewritten to the replacement or to what now holds; a record of the decision keeps it.

## Edge Cases

- **The criterion duplicates an existing one** — a normalized-whitespace, case-insensitive comparison is the same dedup shape `append-question` applies to `## Open Questions`; a match reports the existing entry rather than appending a near-twin.
- **The spec is `draft`** — `/{project}:clarify` already owns this and the route should not compete with it.
- **The spec is `done`** — the route takes the `done → in-progress` back-edge for a new criterion, which spec 084 states as owed code; the second Resolved Question below settled that, and this bullet said "part of the open question" while the question was still open.
- **A missing `## Acceptance Criteria` section** — created in template order, the way `append-question` creates a missing `## Open Questions` section, rather than refusing.
- **The criterion describes behavior with no implementation yet** — that is the normal case on a reopened spec, and is exactly why it lands unchecked.
- **The replaced criterion is ticked on a `done` spec** — it is deleted all the same, since its requirement no longer holds, and the spec reopens through the unticked replacement. A correction, where the code is right and only the text is wrong, is the in-place edit above instead, and keeps its label.
- **The draft contradicts another spec's criterion** — that spec owns it, so the route names it, says to target that spec, and changes neither.

## Open Questions

*None — see Resolved Questions.*

## Resolved Questions

- **Which command owns the route?** **`/{project}:amend`, as a third classifier
  route (question / scenario / criterion).** Resolved 2026-08-17.

  The deciding property is which command already performs a back-edge mutation
  on a classified input, and that is amend by its own contract: it documents
  the question route (`clarified` / `planned` / `in-progress` → `draft`) and
  the scenario route (`done` → `in-progress`) as writes it performs itself.
  `clarify.md` disclaims the role in its own body — *"This command is the
  resolver, not the back-edge entry point"* — and its non-`draft` handling is a
  recovery branch for *"a state that should not occur via normal usage"*.
  Routing criteria through clarify would widen a gate its documentation calls
  load-bearing and re-blur the split spec 014 drew deliberately.

  The objection recorded in the question — that amend's Scope Boundaries forbid
  other artifact edits — is real but narrow: amend already writes questions,
  scenarios, tasks, status and the session file, so criteria extend that list
  rather than opening a new class of write.

- **On a `done` spec, back-edge or refuse?** **Back-edge to `in-progress` — and
  no lifecycle change is needed, because the edge already exists.** Resolved
  2026-08-17.

  The question was posed on the belief that §spec-lifecycle defines the `done`
  back-edge as scenario-triggered. It does not: its back-edge via owed code
  reopens a `done` spec exactly while its `tasks.md` holds an unchecked box or
  its `spec.md` an unticked criterion. A new acceptance criterion is an
  unticked criterion, so the edge already applies and the criterion route
  reopens the spec once `check-owed-work` reports it; it adds no second
  trigger.

  Refusing was additionally ruled out by what followed from it: a refused
  criterion would have been recorded somewhere no gate read. A reopened spec
  routes the criterion to its judge instead: `/{project}:review`'s criteria
  step judges every criterion, and `check-artifacts` reports a `done` spec
  holding an unticked criterion as drifted.

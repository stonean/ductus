---
next-task: 29
---

# 023 — `ductus` Refinement Tasks

Tasks derived from the [plan](plan.md).

## Phase C — Follow-on scenarios

## 27. Make `/specify`'s brownfield capture behave as 011 specifies (deferred from 011's review)

- [x] `framework/commands/specify.md` writes the spec body (step 6) before its step 9 gate, displays one next step, `/{project}:clarify` (step 10), and on a name conflict stops with no `/{project}:target` suggestion (step 5), while 011's spec, §Capture Phase via `/specify` and its Resolved Question "Pipeline fit", requires the draft presented for review before writing, a post-capture message listing `/{project}:amend`, `/clarify` and leaving it at `draft` with no prescribed next step, and a `/target` suggestion on a conflict; this spec folded `/capture` into `/specify`, so make the command do all three, with `runtime/tests/specify_command.rs`'s step list, the `specify-basic` golden, and a test that fails without each

- **Done when**: `/specify` presents the draft before writing it, lists the three post-capture options with no prescribed next step, and suggests `/{project}:target` on a name conflict, each held by a test; deferred here by 011's review (the agent's recommendation, adopted by the operator, 2026-12-08)

## 28. Disposition out-of-spec finding: under `ductus exec` a `created: false` from `create-feature` does not end `/specify`'s walk

- [x] `runtime/src/interpreter/stops.rs` — a domain outcome ends no walk by default and no stop names `create-feature`'s `created: false`, so under `ductus exec` the name conflict `framework/commands/specify.md` step 7 says stops the run walks on to `label-criteria`, `lint-markdown` and `write-session`; found while implementing task 27 — waived: `create-feature` numbers the directory past every one under the spec root, or under its identifier, so `created: false` is reached only when another creator makes that directory between the numbering and the write, and the walk that goes on then labels, lints and targets the spec the session already targets or, with none seeded, the existing spec the result names, creating and overwriting nothing

- **Done when**: the finding is fixed, deferred, or waived, with a waiver's reason written on the task

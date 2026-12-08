---
next-task: 28
---

# 023 — `ductus` Refinement Tasks

Tasks derived from the [plan](plan.md).

## Phase C — Follow-on scenarios

## 27. Make `/specify`'s brownfield capture behave as 011 specifies (deferred from 011's review)

- [ ] `framework/commands/specify.md` writes the spec body (step 6) before its step 9 gate, displays one next step, `/{project}:clarify` (step 10), and on a name conflict stops with no `/{project}:target` suggestion (step 5), while 011's spec, §Capture Phase via `/specify` and its Resolved Question "Pipeline fit", requires the draft presented for review before writing, a post-capture message listing `/{project}:amend`, `/clarify` and leaving it at `draft` with no prescribed next step, and a `/target` suggestion on a conflict; this spec folded `/capture` into `/specify`, so make the command do all three, with `runtime/tests/specify_command.rs`'s step list, the `specify-basic` golden, and a test that fails without each

- **Done when**: `/specify` presents the draft before writing it, lists the three post-capture options with no prescribed next step, and suggests `/{project}:target` on a name conflict, each held by a test; deferred here by 011's review (the agent's recommendation, adopted by the operator, 2026-12-08)

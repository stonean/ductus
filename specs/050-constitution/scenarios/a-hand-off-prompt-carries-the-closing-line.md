---
section: "Follow-on scenarios"
---

# A-hand-off-prompt-carries-the-closing-line

## Context

An adopting project on 0.67.0 reported that [§pipeline-boundaries](../../../framework/constitution.md#pipeline-boundaries)' *End a report with the remaining work* leaves no room for a reply that ends with a hand-off prompt. Its operator runs each pipeline command in a fresh session, so a command's reply ends with a prompt the operator pastes there. The prompt carries the remaining work, and its last lines are the commands that start that session. The bullet required the reply's last line to be the closing, and it names itself no default a project may replace, so neither a project nor a shared source could reconcile the two without loosening the floor ([§governance-precedence](../../../framework/constitution.md#governance-precedence)). The report also named a reply whose length the operator states, and one that ends by asking for an approval or a decision. This repository's own hand-off, one fenced block that starts with `/ductus:target`, met the same conflict: the reply's last line was the block's closing fence.

## Behavior

The bullet states, and every project receives:

- **A hand-off prompt holds the closing.** When a reply ends with a hand-off prompt, the closing (*No further work identified*, or the tagged outstanding items) is the prompt's last content, followed only by the lines that start the next session, wherever those lines sit. So the rule holds for a prompt that starts with its commands and for one that ends with them, and no project writes a replacement.
- **The operator sets the length.** A reply on finished work is short unless the operator sets its length, and it still closes with the remaining work.
- **The reason and the boundary stay.** Nothing is left to infer, and listing an item disposes of nothing.

Beside it:

- **A decision the reply asks for is an item**, as `reports-end-with-the-remaining-work`'s edge case says. An item only the operator can decide is listed last in the closing as the operator's decision and asks for that decision there, so the reply still closes with it, and the bullet, whose items already say a decision is the operator's, gains nothing for it.
- **The earlier scenario agrees.** `reports-end-with-the-remaining-work` says what the reply closes with, not what its last line is, wherever a hand-off prompt holds the closing.

Each of the three decisions is the agent's recommendation, adopted by the operator, 2026-12-03.

## Edge Cases

- **A hand-off prompt with no remaining work** still carries *No further work identified*, so the next session reads that nothing is owed.
- **The constitution's size.** The bullet's growth is paid for by cutting restated text, never by raising `scripts/lint-governing-size.sh`'s ceiling.

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

*None yet.*

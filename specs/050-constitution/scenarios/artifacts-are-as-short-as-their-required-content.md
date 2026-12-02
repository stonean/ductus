---
section: "Follow-on scenarios"
---

# Artifacts-are-as-short-as-their-required-content

## Context

The owner asked on 2026-10-28 that everything the pipeline writes into an artifact be succinct without losing information the artifact requires. `the-constitution-states-rules-not-stories` set that shape for the constitution's own rules; nothing stated it for any other artifact, so adopters had no rule for their specs, plans, tasks, scenarios, rules, inbox items or records.

## Behavior

- `framework/constitution.md` §text-first-artifacts **Principles** carries this bullet, as the owner approved it on 2026-10-28, its bold lead opening with *complete, correct, clear, succinct* since 2026-12-02 (the words in the bullet the owner's decision; the four words, their order and their place the agent's recommendation, adopted by the operator, 2026-12-02):

  > **Complete, correct, clear, succinct: write each artifact as short as its required content allows, and no shorter.** Required content is what a gate, a check, or a later reader acting on the artifact needs: every claim with its reason and boundary, its provenance (§grounding), and what is outstanding (§design-principles). Cut the rest: restatement (point at the canonical source, §drift-prevention), how a decision was reached (git keeps it), examples a rule does not need, and hedges. A cut that drops required content is a defect, not a saving. Nothing enforces this beyond `check-artifact-size`'s advisory read-size finding and the pre-commit hook's refusal of a commit that grows a project file or a part of one past its limit.

- "Required" is defined by pointing at the rules that already demand content, not by restating them, so it cannot drift from them.

## Edge Cases

- **The ceiling.** The bullet was 599 bytes (`wc -c`, newline included, 2026-10-28), and `framework/constitution.md` was 49,997 bytes against the 50,000-byte ceiling `scripts/lint-governing-size.sh` then enforced; it landed within the ceiling (`plan.md` §The constitution fits one read) by cutting at least 596 bytes elsewhere, measured before it was planned, keeping verbatim the passages other specs quote. The lead's four words added 36 bytes on 2026-12-02 against the 49,000-byte ceiling, paid for the same way (`plan.md` §Artifacts are as short as their required content).
- **No copies.** The constitution loads at startup and every command reads it, so no command or template restates the rule (§drift-prevention).
- **Existing artifacts are not swept, except the four project files.** The rule governs what is written; it orders no pass over existing artifacts, which meet it when next edited. `AGENTS.md`, `system.md`, `events.md` and `errors.md` are the exception: `/{project}:prune --project` walks them (075).

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

*None yet.*

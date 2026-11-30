---
next-task: 11
---

# 046 — Scenario open-question visibility Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 10. Feature-targeted clarify resolves scenario open questions (AC33)

- [ ] `framework/commands/clarify.md` and `framework/reference/clarify.md`: a feature-targeted run walks each scenario carrying open questions after the spec body's, in `read-spec`'s scenario order and one question at a time, in every gate branch, the `already {status}` and `done` branches included, moving each answer to its scenario's `## Resolved Questions`; the Gate table, step 2's branches, Scope Boundaries' writes and the **Scenario open-question report** say so, and the count each branch turns on stays the body's
- [ ] `runtime/src/interpreter/mod.rs`: `/clarify` step 6's `askClarifyQuestion` round trips cover a feature-targeted run's scenario questions after the body's, each request naming its scenario. The runtime core is 022's surface, and 022's scenarios already link to 046 (`scenario-open-question-signal` among them), so a `cross-spec-impact:` entry on 046 would read discharged at once and hold nothing: the next item's correction of that scenario is what records the change in 022
- [ ] The sibling statements of the old boundary are corrected: 022's scenario `scenario-open-question-signal`, whose Cross-spec impact paragraph says resolution is independent and quotes 046's former heading, and 009's spec, whose Edge Cases bullet on feature-level clarify says the user must target the scenario
- [ ] Tests, each proven to fail without its behavior (`QUAL-TEST-001`): a feature-targeted exec walk over a spec with no body question and one scenario question asks it and writes the answer to that scenario; the body's count and the branch it takes are unchanged; any golden the change moves is re-blessed alone
- [ ] 046's plan design record gains the decision, AC33 superseding AC3, and its Affected Files table the files above

- **Done when**: AC33's behavior holds on both the host and exec paths, its tests pass and fail with the behavior removed, and the stale sibling statements are corrected

---
title: "008-security-rules — tasks"
next-task: 53
---

# 008 — Security Rules Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 51. BE-ERR-001 flags what its Statement requires

- [x] Implement the behavior described in `scenarios/be-err-001-flags-what-its-statement-requires.md`

- **Done when**: the scenario's described behavior is correctly implemented and tested.

## 52. Fix the real bugs 079's re-judging of stored waivers deferred here (079's AC31)

- [x] `BE-API-001`'s Statement requires frame protection on every HTTP response while its Verification table sets `frame-ancestors` on HTML responses only, and the two OWASP sources it cites disagree on a non-HTML response: decide the scope against fetched copies of both, and align the Statement and the table
- [x] `BE-AUTHN-017` and `security-frontend.md` `FE-STORAGE-004` warn on the same session-cookie `Domain` defect and neither names the other, as the data model's rule format (item 5) requires: name the owner and give the other its yield
- [x] `BE-ERR-001` and `BE-ERR-003` can both fire on one unhandled exception whose trace reaches a production client, and neither names the other: name the owner and give the other its yield
- [x] The data model's rule-ID grammar does not say whether a fenced heading or `DEPRECATED` label defines anything, and `check-rule-ids` and `section_label_lines` (`runtime/src/primitives/rule_sections.rs`) read fenced lines while `parse_rule_sections` skips them: state it, then make every reader agree, with a test

- **Done when**: each rule text and reader agrees with the data model, a rule edit cites the fetched source it rests on, and the grammar's readers are tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

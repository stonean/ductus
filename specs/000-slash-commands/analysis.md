---
spec: 000-slash-commands
last-run: 2026-12-03T18:57:10Z
analyzed-against: aa33106dc774f5bc55148381f306320126e99810
hard-fail: 0
blocking-findings: 0
advisory: 0
unexamined: 8
analyzed-digest:
  plan.md: 09bcfd58c62cc180e4c228f55f1b4c6cd181d47adbbb70014ecec72b217e8c43
  review.md: c587b6f398d9cef2469e2cbb3d4956727c7b2fb48c17c1e55ffb489851f7b7e5
  scenarios/a-done-stop-says-the-request-is-not-built.md: 3da4475806fa1b145c6a1be28ed0d6333b2e700e0e7c9d5a01e42ba3309ee2b6
  scenarios/analyze-reads-the-layout-derived-command-set.md: 134abf405d47afc5d4b055bd91105293db6ba2b434a82d0c1ea2a908a1f2e4d7
  scenarios/clarify-one-at-a-time.md: 74531377a3ba6862619c2a4aaf861084da5b53d69ac09a39f28740176f5c078d
  scenarios/command-autocomplete-summary.md: 28e5556dee257eade7e83f8146c5a4a028c3e2c419d36a3460b23f47e479dc37
  scenarios/criterion-route-after-draft.md: b5f1749bd79f7e2fc10579c37e61d9bd6e976ad4c435c7391aef6affb65d1802
  scenarios/dashboard-dependencies-column.md: d1ce2860d34e9be0e4f34bb67651645e92b709bca1a1572833259923b9da0428
  scenarios/implement-skips-planned-prompt.md: adeb014c4192e84543d733fcf27f12907c2cada0d4950af9782a6168a6fac1c3
  scenarios/implement-stops-below-planned.md: 401a0302dd555050148f7802e1418573d669a895dfcaa54d8773d457fd60f2f6
  scenarios/scenario-without-task-visibility.md: 2b06ca0a1e1802fabbcb3252d6308aa5bea76b29807a19073790fb25e96f7291
  scenarios/target-argument-parsing.md: b91e1ec533ba1730f5b3760219ef3817c6238298ae8c351670a6edc9b6bb6db3
  scenarios/target-clear-flag.md: d8643fa449531ae27ca6a681f0e3892d12924b2083dda3df12e73eca02038490
  scenarios/target-names-the-step-the-gate-would-name.md: 0d3ff3d98704f5df2d560838f193b1daadf073a62e5039ce9b215259b41bd31b
  scenarios/validation-gates.md: ad40135b38a38f59e616f28469869744f79196b625742bb013111475d72e4a07
  spec.md: 8d69295b105fcc707b45d6ccf3d7b09f5d9fa612fc475598fcc56662849aa703
  tasks.md: 4b8906662df78a3e50b68f5701b7c8c1c138e359a078faedf98c783b98390a68
unexamined-by-reason:
  anchor-target-unjudgeable: 1
  never-existed: 2
  not-a-live-claim: 1
  root-absent: 1
  ships-to-adopter: 3
rule-digest:
  accessibility-frontend.md: 20fb956e35bb749f061090adf631329bafe3e37662a4e47b0076b697784bbf50
  api-backend.md: 8e496f92a50b68b1ae8b1954e30a85dd142dc65d3b3882089f9c48560096d800
  concurrency-backend.md: 2650d82125bd67945fd327f7fb9f76c57ca10d165925733139afa3cd50562dd4
  configuration-cross.md: 050a5b8dd375fe4790f5d92753db27ae53ac730db1557cbee84b923b72499ca9
  observability-backend.md: 5bcb2fd18edbec49ac4d007deff21dbe838f5868039a77f98b3c6f443131ee47
  performance-backend.md: f14131dc59688f068afb1c239aa5a6031b163bfac1ec702f2d28df808e26b814
  performance-frontend.md: 892bcab669f003264587558fe8234c3efcdfd835e93b38c9eeb07060f1e9e037
  quality-cross.md: fe166676f0783399c7c2fba6182c65784cd5c429b02d831911823cad1bf608a6
  reliability-backend.md: 26c045df79b6a99319bd7dfa09490b4a2d5ac742eee70a6b3ad0235d49093d2a
  security-backend.md: 5743da5f3f99f549713b6dcc80f5d88ee6bed197536260d991689ca249ea824a
  security-cross.md: 26e287f06cdca2744d0972cbf7cf6a48f27d869526dd86c7c375ac4bdc0dadce
  security-frontend.md: 9a200916d11a5597a6860d1538840bf7d9aa573bddce953a0bef604379d1451b
section-digest:
  "plan.md": de54adb0d54e783b
  "plan.md#000 — Slash Command Templates Plan": b37abb06c986c941
  "plan.md#A `done` stop says the request is not built": 114412622f2527c1
  "plan.md#Affected Files": a3730044c7d9b30d
  "plan.md#Analyze and markdownlint": bf48413c1d940af9
  "plan.md#Considered: a single-file command reference instead of one file per command": 5415d8bfa6bf41df
  "plan.md#Considered: using a different placeholder syntax (e.g., `{{project}}`, `$PROJECT`)": 4d7abdb43e312fd6
  "plan.md#Deriving from the source project": 4026e60e0666b5e4
  "plan.md#Directory location": d02094d71ab564ac
  "plan.md#Open Questions Resolved": 06f01e106515972f
  "plan.md#Overview": 713a486b9fcd20a2
  "plan.md#Parameterization approach": b5f24792078634d0
  "plan.md#Technical Decisions": ad85a1d406c0b799
  "plan.md#Trade-offs": 6d48e49804e54ced
  "plan.md#`/amend`'s criterion route writes with host tools, not a primitive": 9e94d597e596d026
  "plan.md#`/target` names the completion gate's next step from `check-review-gate`": 26d4d9c7f67eed13
  "scenarios/a-done-stop-says-the-request-is-not-built.md": ab1d0ab63609a657
  "scenarios/a-done-stop-says-the-request-is-not-built.md#A-done-stop-says-the-request-is-not-built": ce8b349bbd35e5df
  "scenarios/a-done-stop-says-the-request-is-not-built.md#Behavior": a1473dcb41e7899c
  "scenarios/a-done-stop-says-the-request-is-not-built.md#Context": 4bd865822104b553
  "scenarios/a-done-stop-says-the-request-is-not-built.md#Edge Cases": 5337b6f14d7d4fa2
  "scenarios/a-done-stop-says-the-request-is-not-built.md#Open Questions": 20edda8881516e4e
  "scenarios/a-done-stop-says-the-request-is-not-built.md#Resolved Questions": bea6961055ea1982
  "scenarios/analyze-reads-the-layout-derived-command-set.md": b9c1c92fff272e05
  "scenarios/analyze-reads-the-layout-derived-command-set.md#Analyze-reads-the-layout-derived-command-set": 18779364bb46dfa5
  "scenarios/analyze-reads-the-layout-derived-command-set.md#Behavior": 02659dd4a0977460
  "scenarios/analyze-reads-the-layout-derived-command-set.md#Context": bb4391863d5cf260
  "scenarios/analyze-reads-the-layout-derived-command-set.md#Edge Cases": 186fad2721d31bb5
  "scenarios/analyze-reads-the-layout-derived-command-set.md#Open Questions": 9fc5979d590cdb97
  "scenarios/analyze-reads-the-layout-derived-command-set.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/clarify-one-at-a-time.md": fd5017c238f4567e
  "scenarios/clarify-one-at-a-time.md#Behavior": c1be9895a74e47b2
  "scenarios/clarify-one-at-a-time.md#Clarify One at a Time": 3c6c95cee0ab5bc3
  "scenarios/clarify-one-at-a-time.md#Context": 2182ca03df236ed4
  "scenarios/clarify-one-at-a-time.md#Edge Cases": 6a2824201beb7435
  "scenarios/command-autocomplete-summary.md": 4e26368bf42dd068
  "scenarios/command-autocomplete-summary.md#Behavior": 8fc437e1f2836cfd
  "scenarios/command-autocomplete-summary.md#Command Autocomplete Summary": 38b8796357a1a6e3
  "scenarios/command-autocomplete-summary.md#Context": 2b702722db240086
  "scenarios/command-autocomplete-summary.md#Edge Cases": a6a45a1d0c0a0366
  "scenarios/command-autocomplete-summary.md#Open Questions": 146e15c870a0b7bc
  "scenarios/command-autocomplete-summary.md#Resolved Questions": 728de833d580ac9f
  "scenarios/criterion-route-after-draft.md": fc777b4e5eee2619
  "scenarios/criterion-route-after-draft.md#Behavior": 037d092084dd79b6
  "scenarios/criterion-route-after-draft.md#Context": 227889ccfe4968f5
  "scenarios/criterion-route-after-draft.md#Criterion-route-after-draft": d65e6041ef5163c4
  "scenarios/criterion-route-after-draft.md#Edge Cases": 9e7c91afa93b92cc
  "scenarios/criterion-route-after-draft.md#Open Questions": a474af12b9f56e5a
  "scenarios/criterion-route-after-draft.md#Resolved Questions": c3252bf3d9b32934
  "scenarios/dashboard-dependencies-column.md": fc777b4e5eee2619
  "scenarios/dashboard-dependencies-column.md#Behavior": 096e547a3b6724ab
  "scenarios/dashboard-dependencies-column.md#Context": 37c08bfc44bf8e9c
  "scenarios/dashboard-dependencies-column.md#Dashboard-dependencies-column": bbb55eddfb61c63a
  "scenarios/dashboard-dependencies-column.md#Edge Cases": 0a68fe8e4c8f14e0
  "scenarios/dashboard-dependencies-column.md#Open Questions": 9fc5979d590cdb97
  "scenarios/dashboard-dependencies-column.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/implement-skips-planned-prompt.md": ab1d0ab63609a657
  "scenarios/implement-skips-planned-prompt.md#Behavior": 99bfbd55fea1cda0
  "scenarios/implement-skips-planned-prompt.md#Context": ca78492ce34ae323
  "scenarios/implement-skips-planned-prompt.md#Edge Cases": 2f3d810299cb7251
  "scenarios/implement-skips-planned-prompt.md#Implement-skips-planned-prompt": 2a8695d3939cb0e6
  "scenarios/implement-skips-planned-prompt.md#Open Questions": 9fc5979d590cdb97
  "scenarios/implement-skips-planned-prompt.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/implement-stops-below-planned.md": ab1d0ab63609a657
  "scenarios/implement-stops-below-planned.md#Behavior": 1a6c6a8467c6d738
  "scenarios/implement-stops-below-planned.md#Context": a83bc53c49d0bd9d
  "scenarios/implement-stops-below-planned.md#Edge Cases": 788cbce1ae069ff5
  "scenarios/implement-stops-below-planned.md#Implement Stops Below Planned": 9c082439ab35f297
  "scenarios/implement-stops-below-planned.md#Open Questions": 9fc5979d590cdb97
  "scenarios/implement-stops-below-planned.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/scenario-without-task-visibility.md": fc777b4e5eee2619
  "scenarios/scenario-without-task-visibility.md#Behavior": 307cc558bbfe4f23
  "scenarios/scenario-without-task-visibility.md#Context": 2edae78cc46146aa
  "scenarios/scenario-without-task-visibility.md#Edge Cases": 5fced0737cc8c54a
  "scenarios/scenario-without-task-visibility.md#Open Questions": a474af12b9f56e5a
  "scenarios/scenario-without-task-visibility.md#Resolved Questions": 655f3e1faa47a6c7
  "scenarios/scenario-without-task-visibility.md#Scenario-without-task-visibility": d3d0b4bcce635117
  "scenarios/target-argument-parsing.md": 04dd8d245bf0d9d2
  "scenarios/target-argument-parsing.md#Behavior": 2889f5fd6abba985
  "scenarios/target-argument-parsing.md#Context": ce52b6da585242ef
  "scenarios/target-argument-parsing.md#Edge Cases": 6baf5488d29ab067
  "scenarios/target-argument-parsing.md#Target Argument Parsing": 99d92235a7c0d2eb
  "scenarios/target-clear-flag.md": fc777b4e5eee2619
  "scenarios/target-clear-flag.md#Behavior": 87cce1241971f6e0
  "scenarios/target-clear-flag.md#Context": 9d54337c80094ff7
  "scenarios/target-clear-flag.md#Edge Cases": 503657e44417a331
  "scenarios/target-clear-flag.md#Open Questions": 9fc5979d590cdb97
  "scenarios/target-clear-flag.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/target-clear-flag.md#Target-clear-flag": f2eb83cd2c48b1c8
  "scenarios/target-names-the-step-the-gate-would-name.md": fc777b4e5eee2619
  "scenarios/target-names-the-step-the-gate-would-name.md#Behavior": ea6579f8926dddd5
  "scenarios/target-names-the-step-the-gate-would-name.md#Context": 068868a297f371cf
  "scenarios/target-names-the-step-the-gate-would-name.md#Edge Cases": dbfa78d14136aeef
  "scenarios/target-names-the-step-the-gate-would-name.md#Open Questions": 9fc5979d590cdb97
  "scenarios/target-names-the-step-the-gate-would-name.md#Resolved Questions": b5f7b98fb3491576
  "scenarios/target-names-the-step-the-gate-would-name.md#Target-names-the-step-the-gate-would-name": 268235a1e4bf37c9
  "scenarios/validation-gates.md": 3a7987ea7146487b
  "scenarios/validation-gates.md#Behavior": 29ab98cdbf8ff7c1
  "scenarios/validation-gates.md#Checkbox marking (implement)": a442e5eb2a880cbb
  "scenarios/validation-gates.md#Context": 97bccad7359b566d
  "scenarios/validation-gates.md#Edge Cases": 9d3b74de996f1b2d
  "scenarios/validation-gates.md#Validation Gates": c191018ca291f133
  "scenarios/validation-gates.md#Validation before status transitions (clarify, plan, implement)": 6ac59945673da4e0
  "spec.md": 037b4eb832631220
  "spec.md#000 — Slash Command Templates": 517972b0c7dabda8
  "spec.md#Acceptance Criteria": 9ff510356157a2ef
  "spec.md#Behavior": b35f93c459416fba
  "spec.md#Command Set": fca1f63747620730
  "spec.md#Gate Enforcement": 871cd5fa6f4b37e4
  "spec.md#Parameterization": 5cfcdfd33392fa80
  "spec.md#Pipeline commands (run in order)": 64b9648a21767e45
  "spec.md#Problem": 22a32736e64616e9
  "spec.md#Resolved Questions": e2cadbd7636ae98d
  "spec.md#Session State": 155d6d716c438b83
  "spec.md#Template References": 69591330acb81820
  "spec.md#Utility commands": 4adc0884971ab306
rule-verdicts:
  BE-PAYLOAD-001: {verdict: addressed, cite: "scenarios/dashboard-dependencies-column.md#Behavior"}
rules-judged: 306
rules-carried: 0
blocking: false
dispositions:
  fixed: 0
  deferred: 0
  waived: 0
  undispositioned: 0
---

# Analysis — 000-slash-commands

## Summary

0 hard-fail, 0 blocking, 0 advisory; not blocking. 8 unexamined target(s). Dispositions: 0 fixed, 0 deferred, 0 waived, 0 undispositioned.

## Hard failures

*None.*

## Blocking findings

*None.*

## Advisory findings

*None.*

## Deferred to other specs

*None.*

## Contradictions

*None.*

## Unexamined targets

- anchor-target-unjudgeable: 1
- never-existed: 2
- not-a-live-claim: 1
- root-absent: 1
- ships-to-adopter: 3

## Fixed in this run

*None.*

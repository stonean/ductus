---
next-task: 38
---

# 048 — Ductus-Acquired Runtime Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## Phase A — Follow-on scenarios

### 28. Record the 2026-10-29 review, analyze, and pass the completion gate

Handoff state, 2026-10-30. The review record is written (`0af1f01a`: three re-read rounds; the third round's findings routed to 051 task 35, which `ea859f7c` has since landed). `/ductus:analyze` then found 17 blocking findings against the rules as rewritten since the 2026-09-30 record; the owner decided each, and the fixes are the commit after `c8314288` whose subject names 048's analysis (spec and plan pointers, `{probe-timeout}`, the pin's grammar, a proxy value that does not parse refusing every fetch, `SSL_CERT_*` captured at startup, `--*-json` paths held to a staging directory, the hook's echoed version kept printable). That commit is `d4b75e66`, and its re-read found 1 MUST, 7 SHOULD and 10 NOTEs, recorded with recommended dispositions as task 30 (handed off by the owner, 2026-10-30, undecided). `/tmp/review-048/analysis_findings.py` drafted the analysis record's 39 findings and is scratch: re-derive them from `d4b75e66`'s message. Task 30 and task 29 are ticked, so nothing is owed beyond this review's record, `/ductus:analyze`'s re-check with `write-analysis` and its dispositions, and the completion gate verifying each criterion (AC9, AC15 and AC22 were edited); `BE-INPUT-016` stays blocking until 008 task 35 adds the forward-proxy clause.

- **Done when**: review.md records the review with no outstanding MUST or SHOULD, analysis.md is current, and `check-review-gate` passes for 048

### 36. The crates.io publish needs the push CI on the tagged commit (AC26)

- [x] `.github/workflows/framework-checks.yml`, `.github/workflows/generators.yml` and `.github/workflows/runtime.yml` each take `workflow_call:` beside their push and pull-request triggers
- [x] `.github/workflows/runtime-release.yml` runs the three as jobs of its own run on the tagged commit, and `publish` needs each of them, with the reason in its comment
- [x] `scripts/lint-release-ordering.sh` gains a fifth property: `publish` waits, directly or through other jobs, for a job calling each of the three workflows; `scripts/tests/test-lint-release-ordering.sh` proves it passes on the real workflow and fails with each call removed and with a call `publish` does not wait for, each proven to fail with the property removed (`QUAL-TEST-001`)
- [x] In the commit that makes them true, 048's scenario `release-halves-publish-together`, its plan's release-surface decision and Affected Files, a Resolved Question recording the owner's rule and the adopted option (2026-12-02), and `.ductus/docs/agents/developing-ductus.md` §Cutting a release state that a tag publishes only once the push CI passes on its commit; sweep by meaning every live artifact stating what `publish` waits for

- **Done when**: `actionlint` passes on the four workflows, the lint passes on `runtime-release.yml` and its test passes with every new case failing without the fifth property, and every artifact the sweep found states that the publish needs the push CI

### 37. Fix the real bug 079's re-judging of stored waivers deferred here (AC34)

- [ ] `framework/bootstrap/hooks/ductus-pre-commit` halts with "It has no <primitive> subcommand" when its probe's `mktemp` fails or its watchdog ends a hung probe, naming the wrong cause: name each cause in the halt, with a case in `scripts/audit/adopter-shell-behavior.sh`

- **Done when**: each way the probe can fail halts naming its own cause, tested; deferred here by 079's task 52 (the agent's recommendation, applied under the operator's delegation, 2026-12-07)

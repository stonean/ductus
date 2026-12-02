---
next-task: 13
---

# 025 — Rule-file opt-out via `.ductus/config.toml` Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 11. AC10 in the runtime: an analysis judges no disabled rule file's rules

- [ ] One function in `runtime/src/primitives/discover_rule_files.rs` validates the entries and derives the disabled set with its notices; `discover-rule-files` under `all`, `rule_verdicts::load_universe` and `payload::load_rules` call it
- [ ] `discover-rule-files` under `all` emits the notices and lists `disabled`, its `verdicts` leaving their rules out, while `selected` and `rule-files` keep every file; the exec walk emits the notices as progress lines
- [ ] Descriptions and doc comments: `discover-rule-files`, its `all` argument, `write-analysis`, `InvalidDisabledRuleFile`
- [ ] Tests over one fixture with a project-authored disabled file, in both directions: no `verdicts` list, `rule-digest` or `unjudged-rules` holds its rules; `check-rule-ids` resolves a citation of one; the notice on both paths; a malformed entry halts each reader; an entry added then removed reads `rule-files-changed` once and then reuses
- [ ] AC7's corrected text, in the commit that lands the halt
- [ ] Mutation-list entries for the new code, each mutant killed, and any list the moved code anchors re-anchored

- **Done when**: an analysis on either path judges no rule of a file `[[review.disabled-rule-files]]` lists, names the file in its `disabled-rule-file:` notice, still resolves a citation of its rules, and halts on a malformed entry, each proven by a test that fails without its behavior; AC7 states the halt.

## 12. AC10 in the framework and the corpus: every description of the opt-out names both readers

- [ ] `framework/commands/analyze.md` step 14 and the loaded files a yield reads; **§Rules (blocking and advisory)** in `framework/reference/analyze.md`
- [ ] `framework/constitution.md` §rules' filename-suffix sentence
- [ ] `framework/bootstrap/ductus.md`'s note on the key, `README.md`, `docs/rules.md`
- [ ] 025's section-placement Resolved Question, now with two readers; 037's and 088's Resolved Questions corrected by tense
- [ ] Signposts in 022's and 082's specs back-linking 025
- [ ] `scripts/stale-literals.sh` run over the change, each remaining hit updated or its reason named

- **Done when**: every live artifact describing `[[review.disabled-rule-files]]` says it binds review and an analysis's judging, never its citation checks, and `check-review-gate` finds 025's cross-spec impact discharged. Starts after task 11 lands, since these artifacts state its behavior; the constitution edit also waits until no other session holds `framework/constitution.md` staged.

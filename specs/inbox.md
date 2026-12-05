# Inbox

Capture queue for the todos you record by hand with `/log` — known issues,
ideas, and chores not yet assigned to a feature spec. Items are migrated to
their proper home by `/groom` (see the constitution, §brownfield-inbox).

- [ ] Re-analyze 080, 085 and 088 with `scripts/analyze/`: 022 task 79 (`02d1e627`) edited each one's plan or data model after its last analysis (080 at `d7074a14`, 085 at `a19e6ff2`, 088 at `983a6392`), and no gate reads a done spec's stale analysis; 041 was re-analyzed since (`4b8f6970`). Timing is the owner's call.
- [ ] 067's `plan.md` says `scanned_artifacts` and `body_artifacts` test `covers` "before `is_file`", false since `3dc1a311` moved both to `feature_artifacts` and `symlink_metadata`: correct the claim, which owes 067 a re-analysis (found by 022's review of 2026-12-05, recorded nowhere there as out of its scope).
- [ ] `framework/reference/analyze.md` §Review state drift does not say that `check-artifacts` now names a `review.md` that does not parse (`artifact-unreadable` under `review-state-drift`, since `3dc1a311`); the file is at 49,996 of its 50,000-byte limit, so the sentence needs a cut elsewhere in it first.
- [ ] `.ductus/docs/agents/developing-ductus.md` is at 49,998 of 50,000 bytes: cut it, then record in §Sizing an analysis's judges that 022's analysis of 2026-12-05 (18 cells of about 465 KB, 305 rules against 20 changed sections) took 287K to 327K tokens a judge, about 15 to 25 s a re-judge by `SendMessage`, and in §Sizing a review's parts that 022's review parts of the same day took about 270K to 430K tokens each.
- [ ] Chore: rename the test `a_reset_keeps_the_counter_and_a_file_without_one_gains_none` in `runtime/src/primitives/prune_tasks.rs` to say what it asserts; it costs a chore commit and a project review, so the owner decides when.

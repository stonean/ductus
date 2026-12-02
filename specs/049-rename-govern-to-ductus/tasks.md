---
next-task: 15
---

# 049 — Rename govern to ductus Tasks

Tasks derived from the [plan](plan.md). Complete in order.

## 14. The retired bootstrap path holds a stub naming the installer (AC14)

- [x] `framework/bootstrap/govern.md` becomes the stub AC14 describes, under 1,024 bytes, carrying the `install.sh` one-liner `README.md` gives
- [x] `scripts/audit/transitional-bootstrap-parity.sh` (Family 21) checks the stub's size, its `# govern` heading and the one-liner, and is proven to fail on each (`QUAL-TEST-001`); `scripts/audit/README.md` and `framework/reference/audit.md` describe it
- [x] `runtime/src/primitives/check_step_references.rs` reads `framework/bootstrap/ductus.md` alone, with its tests and a `runtime/CHANGELOG.md` entry; the comments in `scripts/audit/permission-wildcard-position.sh`, `scripts/audit/shipped-anchor-resolution.sh` and `scripts/audit/transitional-bootstrap-parity.sh` and `framework/migrations/ductus-rename.md` state the stub
- [x] In the commit that makes them true, swept by meaning: each ticked criterion asserting the copy (009 AC18, 012 AC1, 022 AC21, 054 AC13, 056 AC6, 064 AC15, 065 AC8, 071 AC7) corrected in place, still ticked; each present-tense claim of the copy in a spec, plan or scenario corrected, an Affected Files row recording an earlier change left as written; 049's constraint paragraph; a signpost back to 049 in each affected spec, and each in 049's `cross-spec-impact:`

- **Done when**: `framework/bootstrap/govern.md` is the stub, Family 21 passes and fails on each broken property, the runtime's step-reference check passes on `ductus.md` alone with `cargo test` green, `scripts/audit/run-all.sh` exits 0, and no live artifact states that `govern.md` is a copy of `ductus.md`

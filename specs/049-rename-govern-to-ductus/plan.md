# 049 — Rename govern to ductus Plan

Implements [049 — Rename govern to ductus](spec.md).

## Overview

The rename is one substitution applied to four distinct token families, plus one genuine
behavior change and one registry entry. The bulk is mechanical and lands as a uniform sweep
across live artifacts (§drift-prevention's mechanical-sweep rule, which leaves no owed work, so `done` specs stay `done`). The
non-mechanical parts are small and enumerated here:

1. **Path resolution gains a third tier.** Before the rename the runtime resolved the project
   config and session file new-first-then-legacy across two locations; the new per-project
   directory made it three. That is runtime behavior, so it is a scenario under
   [022](../022-deterministic-runtime/spec.md), per `AGENTS.md`'s rule that a change to a shared runtime surface lands in the spec that requires it.
2. **A migration entry** converges adopter state the sweep cannot reach.
3. **The bootstrap renames its own entry point mid-run**, which is what makes the cutover
   self-completing rather than a flag day.

Ordering is forced by dogfooding: the runtime must understand both layouts *before* this
repo's own `.govern/` moves, or the binary stops finding its config mid-rename.

## Technical Decisions

### The substitution table, and the order it must be applied in

The sweep is not one find-and-replace. Four token families change, and they nest — `.govern/`
contains `govern`, `mcp__gvrn__` contains `gvrn` — so a shorter rule applied first corrupts a
longer one. Apply longest-first:

| # | Old | New | Reaches |
| --- | --- | --- | --- |
| 1 | `.govern/` | `.ductus/` | per-project directory (`config.toml`, `session.toml`, `scripts/`, `constitution.md`) |
| 2 | `mcp__gvrn__` / `gvrn*` | `mcp__ductus__` / `ductus*` | permission entries |
| 3 | `gvrn` | `ductus` | binary, crate, lib, MCP server key, tag prefix, store filename |
| 4 | `/gov:` and `commands/gov/` | `/ductus:` and `commands/ductus/` | command namespace and installed command dir |
| 5 | `govern` (bare) | `ductus` | project name, `/govern` bootstrap command, repo URL, `bootstrap/govern.md` |

**The must-not-touch list is the load-bearing half.** Five classes survive verbatim; a sweep
that misses any one of them ships a lie or breaks an adopter:

- **Legacy path constants.** `runtime/src/schema/paths.rs` (`LEGACY_CONFIG_FILE =
  ".govern.toml"`, `LEGACY_SESSION_FILE = ".govern.session.toml"`) name files that
  exist in adopter checkouts right now. Rewriting them silently drops the pre-042 fallback.
  `.govern/config.toml` and `.govern/session.toml` join them as a middle tier (see below)
  rather than being rewritten.
- **Version- and tag-adjacent occurrences** — the 69 the spec measured (`gvrn-v0.23.0`,
  `gvrn 0.24.0`, `introduced_in = "0.22.0"`). These name published artifacts.
- **CHANGELOG entries describing past releases**, and the historical `gvrn-v*` tags.
- **Historical migration bodies.** `framework/migrations/govern-dir-consolidate.md` and
  `governance-config-rename.md` describe migrations that genuinely write `.govern/` and
  `.govern.toml`. See the dedicated decision below.
- **Legacy-layout test fixtures.** `runtime/tests/fixtures/**/.govern.session.toml` and
  `.govern.toml` exist to prove the legacy fallback still works;
  `scripts/audit/fixture-session-shape.sh`'s `SESSION_FILES` find asserts on exactly those names.

### Path resolution becomes a three-tier chain

Grounded in `runtime/src/schema/paths.rs`: `CONFIG_FILE` (`.ductus/config.toml`), `LEGACY_DIR_CONFIG_FILE` (`.govern/config.toml`) and `LEGACY_CONFIG_FILE` (`.govern.toml`) form `CONFIG_CHAIN`, and the matching session constants form `SESSION_CHAIN`, each a fixed-size array of `TIERS` entries that `active_path` walks, first-existing-wins, defaulting to the primary for a fresh project; `config_path` and `session_path` walk the same chain for reads and name the oldest tier when none exists.

The rename inserted a tier rather than replacing one: `.ductus/config.toml` is primary,
`.govern/config.toml` the middle tier, `.govern.toml` the oldest, and the same shape
applies to the session file. This preserves
042's guarantee one level up — an adopter who upgrades the binary before re-running the
bootstrap is never broken, on either of the two prior layouts.

This is the one **behavior** change in the spec, so it is 022's: its scenario
`project-directory-resolution-chain` and `specs/022-deterministic-runtime/data-model.md` state the chain. The sweep of `runtime/src/` prose is mechanical and reopened nothing.

### `govern-dir-consolidate` keeps writing `.govern/`; the new migration completes the second hop

`framework/migrations/govern-dir-consolidate.md` is a shipped contract that moves an
adopter's root files *into* `.govern/`. Rewriting its body to name `.ductus/` would make it
claim to do something it does not, and would put its `Introduced in: gvrn 0.22.0` line
(which the spec's Resolved Questions cites by name as a must-survive occurrence) next to
prose describing a release that never existed under that name.

So it is left as written, under AC1's "recording history" carve-out, and composition does the
work. The registry sorts by `introduced_in` ascending
(`framework/migrations.toml`'s "Ordering" comment), which gives three adopter populations one deterministic
path each:

| Adopter's `last_applied` | Runs | Ends at |
| --- | --- | --- |
| < 0.22.0 | `govern-dir-consolidate`, then the rename migration | `.ductus/` |
| ≥ 0.22.0, pre-rename | the rename migration only | `.ductus/` |
| already renamed | neither (idempotent no-op) | `.ductus/` |

Two moves in one run for the oldest population is the cost, and it is paid once. Retargeting
`govern-dir-consolidate` would save that hop at the price of rewriting a published contract —
a bad trade. This is what AC11 asserts.

### The bootstrap renames its own entry point mid-run

`framework/bootstrap/govern.md` → `framework/bootstrap/ductus.md`, and the `/govern` command
becomes `/ductus`. The self-update fetch inside the old bootstrap is what reaches an adopter
without a flag day: one still holding it fetches through GitHub's rename redirect, and the
self-update check writes what the retired path holds (the Self-update check section of
`framework/bootstrap/govern.md` as `gvrn-v0.27.2` holds it). That path held the new bootstrap
until AC14 and holds a stub naming the installer since (below), so their next run tells the
user to run it, and the installer's `/ductus` runs the migration. The redirect only has to
survive until each adopter's next run — which is why the retired repo name can never be
recreated (already recorded in `AGENTS.md`).

Slash-command cleanup then removes the old `commands/gov/` copies, and the migration installs
the new namespace. AC5 is satisfied by the redirect, the stub naming the installer, and the
migration's own summary line naming `/ductus`.

### The retired path holds a stub, not a copy (AC14)

`framework/bootstrap/govern.md` is a stub under 1,024 bytes: frontmatter, a `# govern`
heading, and the `install.sh` line `README.md` gives, with an instruction to change nothing.
A copy of `ductus.md` had to be kept byte-identical by hand on every bootstrap edit, which the
owner retired (2026-12-02); deleting the path instead would 404 the old self-update, whose
abort message names no command, against AC5. The old bootstrap writes whatever the path holds
into the installed command after its post-write check for a `# govern` heading, so the stub is
installed as it is. Family 21 (`scripts/audit/transitional-bootstrap-parity.sh`) holds it to
its size, its heading and `README.md`'s line; `check-step-references` reads `ductus.md` alone,
and the parseability lint lists the stub as reference prose (`runtime/legacy-prose-commands.txt`).

### `[host] project` default and the basename fallback

Grounded in `runtime/src/host.rs` (`FALLBACK_PROJECT = "ductus"`),
`runtime/src/host.rs`'s `defaults` (project defaults to the repo directory basename), and
`scripts/gen-claude-commands.sh` (`PROJECT="ductus"`), all three `gov` before the rename.

This repo's own `.ductus/config.toml` pins `project = "ductus"`. The checkout basename *is*
`ductus`, so the explicit pin and the fallback agree — but the pin stays,
because Family 17 (`host-namespace-parity`) enforces agreement between the config value and the
installed command directory, and an implicit value is one directory rename away from drifting,
as the pin's own comment says.

### Two migration entries, not one

`ductus-rename` and 048's `runtime-store-path` both rewrite an adopter's MCP configuration,
and they are disjoint: `ductus-rename` rewrites the MCP server **key**, the permission entries,
the per-project directory, and the installed command files; `runtime-store-path` rewrites the
MCP **command path** to the acquired-runtime store. Both are registered at
`introduced_in = "0.28.0"` in `framework/migrations.toml`, so the id tie-break runs
`ductus-rename` first; they touch the same file and different keys (`spec.md` §Sequencing with 048).

### Goldens are re-blessed, never hand-edited

`runtime/tests/parity.rs`'s `run_parity_case` supports `BLESS=1` to overwrite goldens from captured stdout.
The sweep changes command names and paths inside every golden under `runtime/tests/golden/`,
so they are regenerated by running the suite with `BLESS=1` after the source sweep — AC8's
explicit requirement. Hand-editing them would defeat the check they exist to perform. Note the
version line is a `{{runtime-version}}` placeholder (`.ductus/docs/agents/developing-ductus.md`, the `BLESS=1` entry), so the
version bump itself needs no bless.

### The retired-name guard gets the new tokens

`scripts/audit/introducing-drift.sh`'s `RENAMED_TOKENS` holds the rename catalog that flags backticked old
names in `done` spec bodies. The rename adds its tokens there. 049 itself is the *introducing*
spec — the old names are the subject of its prose — so it carries the file-scope marker
`<!-- audit:ignore-introducing-drift:file -->` the script documents for exactly this case
(its "File scope" bullet). That is the family's designed exemption for an introducing spec, not a disabled
family, so AC7 is unaffected (AC7 names the installer, registry, namespace, and host-namespace
families).

### No `data-model.md`

The rename introduces no domain entity and no new primitive result shape. It changes two path
*constants* and adds one registry row. The resolution-order contract is the one structural
change: `runtime/src/schema/paths.rs` declares it and `specs/022-deterministic-runtime/data-model.md` records it, which the
022 back-edge updates. Adding a second record here would create the divergent-copy problem
`framework/constitution.md` §drift-prevention's canonical-sources rule exists to prevent.

## Affected Files

Planning aid; the write boundary is derived from git history at implement time.

| File | Action | Purpose |
| --- | --- | --- |
| `runtime/src/schema/paths.rs` | Modify | Three-tier config/session resolution; new constants |
| `runtime/src/host.rs` | Modify | `FALLBACK_PROJECT` → `ductus` |
| `runtime/Cargo.toml` | Modify | Crate, bin, lib name; description; repository URL |
| `runtime/src/**` | Modify | Server key, `TOOL_NAMES` prose, doc comments, error strings |
| `runtime/tests/golden/*.jsonl` | Modify | Re-blessed via `BLESS=1` |
| `runtime/tests/fixtures/**` | Modify | New-layout fixtures renamed; legacy-layout fixtures untouched |
| `framework/bootstrap/govern.md` | Rename + modify | → `ductus.md`; self-update URL, MCP shapes, permission seeds; since AC14 a stub at the retired path naming the installer |
| `framework/commands/*.md` | Modify | Namespace placeholders, primitive prefixes |
| `framework/constitution.md` | Modify | Name, directory, runtime references |
| `framework/migrations.toml` | Modify | New `[[migrations]]` entry |
| `framework/migrations/ductus-rename.md` | Create | Migration procedure body; its notes state the stub (AC14) |
| `framework/migrations/govern-dir-consolidate.md` | **Unchanged** | Records history (AC1 carve-out) |
| `scripts/audit/*.sh` | Modify | Hardcoded names; `introducing-drift` catalog; Family 21 checks the stub and three comments state it (AC14) |
| `scripts/audit/README.md`, `framework/reference/audit.md` | Modify | Family 21 described as the stub check (AC14) |
| `runtime/src/primitives/check_step_references.rs`, `runtime/CHANGELOG.md` | Modify | The step-reference check reads `ductus.md` alone (AC14) |
| `runtime/legacy-prose-commands.txt` | Modify | The stub listed as reference prose (AC14) |
| `scripts/tests/test-transitional-bootstrap-parity.sh`, `.github/workflows/framework-checks.yml` | Create, Modify | Family 21 shown to fail on each broken stub property, as step (af) (AC14) |
| `framework/bootstrap/ductus-procedure.md` | Modify | Pre-run Migrations' marker target follows each directory migration: `.govern/config.toml` after `govern-dir-consolidate`, `.ductus/config.toml` after `ductus-rename` (AC11) |
| `scripts/gen-*.sh` | Modify | `PROJECT`, permission-string emitters |
| `.github/workflows/runtime-release.yml` | Modify | Tag trigger `gvrn-v*` → `ductus-v*`; asset names |
| `README.md`, `AGENTS.md`, `CLAUDE.md` | Modify | Name, install route, contributor-local checklist |
| `specs/{0,1,2,3,4,5,6,7,8,9}*-*/**` | Modify | Sweep minus the published-artifact exception |
| `specs/022-deterministic-runtime/` | Modify | Back-edge scenario + `data-model.md` |
| `.govern/` → `.ductus/` | Rename | Dogfooding |
| `.mcp.json` | Modify | Server key and command |
| `.claude/commands/gov/` → `.claude/commands/ductus/` | Rename | Regenerated, not hand-moved |

## Trade-offs

**Considered and rejected: retargeting `govern-dir-consolidate` to `.ductus/`.** Would spare
the oldest adopters a second directory hop. Rejected because it rewrites a shipped contract to
describe behavior it never had, and strands its `Introduced in: gvrn 0.22.0` line against
prose naming a release that does not exist. Composition costs one extra move, once.

**Considered and rejected: a compatibility shim keeping `gvrn` on `PATH` as an alias.**
Rejected because it keeps the retired name in daily use indefinitely and gives adopters no
signal to converge, which is precisely what the deprecation release on the retired crate does
better — it reaches them at the moment they next look.

**Considered and rejected: sweeping spec bodies wholesale, including version-adjacent
occurrences.** Rejected in the spec's Resolved Questions; recorded here because it is the
tempting simplification. It would make `framework/migrations/govern-dir-consolidate.md` claim
a `ductus 0.22.0` release that was never published.

**Known limitation: the sweep cannot verify the GitHub rename or the crates.io publish.** Both
are out-of-repo operator actions. AC12 covers the crate; the repo rename is verified only by
the adopter-facing URLs resolving, and its one failure mode (recreating the retired repo name)
has no detection — which is why it is recorded as a permanent constraint in `AGENTS.md` rather
than as a check.

**Known limitation: `/ductus:implement`'s derived write boundary was too narrow for this spec's
implementation.** `derive-boundary` returned `["AGENTS.md", "specs/049-rename-govern-to-ductus/**"]`
from the spec directory's commit history, while the rename touched the whole repo, so
implementation seeded an explicit `write-boundary` in the session rather than letting the derived
one block every edit. The rename's own commits now widen the derivation to the zones they touched
(263 globs at `17fe4531`).

# 048 — Ductus-Acquired Runtime Plan

Implements [048 — Ductus-Acquired Runtime](spec.md).

## Overview

Three deliverables that must land as one release, because each is incoherent without the others:

1. **Acquisition** — `/ductus` downloads, verifies, and installs the runtime into `~/.ductus/bin/`, exposes it per project through a gitignored `.ductus/bin/ductus` pointer, and registers that with each agent's MCP config.
2. **The requirement** — the constitutional amendment that makes the runtime mandatory, plus the reference sweep and the two cross-spec reopens it forces.
3. **The release surface** — a repo-root `version` file as the lockstep pin, a publish gate so a tag cannot ship a partial asset set, and every asset published as `.tar.gz`.

The ordering constraint that shapes everything else: **acquisition cannot use the runtime.** `fetch-archive` and `extract-archive` are `ductus` primitives, and `ductus` is what is being acquired. Every acquisition step is host shell work expressed in `framework/bootstrap/ductus.md`'s procedure and pre-authorized in Claude's permission seed. No new primitive is written for this feature.

## Technical Decisions

### Acquisition is host shell work, and that is not a workaround

The runtime exposes `fetch-archive` (checksum-verified download) and `extract-archive` (traversal-safe expansion), both 022's (its plan states each guarantee), and both are exactly what acquisition needs. Neither can be used: the pre-flight phase that acquires the binary runs when the binary is, by definition, absent.

So acquisition is a shell sequence in `ductus.md`'s markdown procedure — `curl`, a checksum tool, `tar`, `mkdir`, `chmod`, the pointer command — and the security properties `fetch-archive` provides in code are restated as procedure steps that Claude's permission seed pre-authorizes in part (see `data-model.md` §Acquisition command set) and Pi, which has no permission gate (`064-pi-host-support`'s host survey), needs none. This is the one place in the framework where a security-relevant sequence has no primitive backing it, and it is worth naming rather than discovering later.

**What each command interpolates** (`BE-INPUT-003`). A host's shell tool takes a command line, so no argument vector is available, and what keeps an operand from changing a command's structure is what the operand can hold. `{pin}` is one line of `MAJOR.MINOR.PATCH` in ASCII digits or the run halts (Source resolution step 5); `{triple}` comes from the closed table in Runtime acquisition step 3; `{tempdir}` is `mktemp`'s output, and every command double-quotes it and each path under it, `{framework-root}` and State B's JSON files included, so a `TMPDIR` holding whitespace stays one operand (the agent's recommendation, adopted by the operator, 2026-12-07); `${DUCTUS_REPO:-…}` is expanded by the shell inside double quotes, and an expansion is never re-parsed as shell syntax; the store and pointer paths are the fixed derived paths. The one operand from configuration, the `[runtime] path`, names a binary the project chose to execute, so a value that altered the command would grant nothing the key does not.

**What the extraction writes** (`BE-INPUT-004`, from 029's review). Branch 2 step 6 lists the release archive and halts unless it holds exactly one regular file, `ductus`, the one member `runtime-release.yml` packs, then extracts that member alone. The only path the extraction writes is that fixed name under the fresh `{tempdir}`, so no entry name the archive carries reaches the filesystem. `runtime-release.yml`'s `acquire` job and `runtime-acquisition.yml` run the same check, so a packaging change that broke it blocks the publish.

The bootstrap already contains the precedent: `ductus.md` fetches the framework archive with a direct `curl` to `codeload.github.com`, chosen over the redirect form because a cross-host redirect defeats a pre-granted `curl` permission (`framework/bootstrap/ductus.md` Archive fetch and extract). Acquisition follows the same shape and the same reasoning.

### The pin lives in a repo-root `version` file

One SemVer line. `runtime/Cargo.toml`, the newest `runtime/CHANGELOG.md` heading, the `ductus-v{version}` tag, and this file all carry the same number, bumped in the release commit.

`/ductus` reads it in the Pre-flight Phase by a direct fetch of `raw.githubusercontent.com/stonean/ductus/{raw-ref}/version` into `{tempdir}` (`framework/bootstrap/ductus.md` Source resolution step 5; scenario `pin-is-readable-when-acquisition-needs-it`). `{raw-ref}` is the one ref the run resolves for the pin, the self-update fetch and the framework archive alike (061), so the pin cannot disagree with the framework revision it describes. Reading it from the extracted archive was rejected: acquisition runs in the Pre-flight Phase, before the archive is fetched, so the file is not on disk when the step reads it.

A self-audit family asserts the three files agree, and the release workflow refuses a tag that names another version before anything is published (`scripts/check-release-tag.sh`, spec AC15). Those two checks are what make the single-number invariant real rather than a convention someone remembers.

### The pointer: symlink attempted, copy on failure, compared on every run

`.ductus/bin/ductus` must hold the resolved binary's bytes without elevated privileges on any supported platform. Rather than branching on OS, `/ductus` attempts `ln -sf`, falls back to `cp` when that exits non-zero, and on every run compares the pointer's SHA-256 with the resolved binary's, re-making a pointer that is missing, dangling or differs. The comparison is what makes the design independent of what `ln -sf` does on a platform. On Linux and macOS it makes a symlink, which follows the store. Under Git Bash on Windows, with `MSYS` unset, it exits 0 and writes a regular file, with Developer Mode on and the shell elevated, so the copy is reached without a failure and goes stale when the store is replaced. A copy that equals the store is left alone. `MSYS=winsymlinks:native` would make a real symlink and is not spelled.

A `cp` over a pointer a running server holds fails on Linux and Windows, so the fallback moves the pointer aside, copies, and removes the moved-aside file. Measurements, with their method (the script, runs, jobs, image and `MSYS` state) are 048's §Edge Cases; the behavior and its edge cases are `scenarios/pointer-follows-the-store.md`'s.

One code path, self-adapting, and no platform detection to keep in sync with the target-triple table. The cost is that a Windows copy consumes disk per project and a digest comparison runs each time — accepted, since the store's primary win is one *download* per machine, and both digest tools are already seeded (`data-model.md`, Acquisition command set).

### The version probe executes the binary

`{store}/ductus --version` prints `ductus {version}` (verified 2026-10-30: `runtime/target/release/ductus --version` printed `ductus 0.59.11`). `/ductus` parses it and compares against the pin.

A recorded marker file was rejected in the spec: this feature *sanctions* hand-placing a binary into the store, so a marker would be stale or absent in exactly the supported cases. Executing the binary also fails usefully — a store entry that will not run reports no version, reads as "no usable runtime", and re-acquires.

### Detection states collapse from three to two

[029](../029-bootstrap-runtime-autowire/spec.md) defined **A** (runtime live), **B** (binary on `PATH`, unwired), **C** (absent → markdown path plus a tip). With acquisition, `PATH` is never consulted and absence is work to perform rather than a state to report:

| State | Condition | Behavior |
| --- | --- | --- |
| **A** | a `ductus`-namespaced MCP tool is in the session inventory | unchanged — deterministic path, no pre-flight work |
| **B** | no such tool | acquire (or resolve the `[runtime]` supplied binary), wire the MCP config, add tool permissions, join the deferred-restart set |

As planned this set was inspected in the Pre-flight abort and State B stopped there. Task 13 (`state-b-continues-in-session`) moved State B's restart to the **Closing restart** at the end of the run, so State B acquires, wires, and then continues through the CLI rather than stopping.

Former State C's tip in `framework/bootstrap/ductus-procedure.md` §Post-Scaffolding Output is deleted, as planned: with the runtime required there is no degraded-but-working outcome left to advertise, and the one case left for it, a failed acquisition, halts in pre-flight before that output is read, with a halt naming every recovery the tip offered (task 24).

### The amendment and the sweep land together

`framework/constitution.md` §runtime-boundary principle 3 and the Opt-in invariant are replaced; §text-first-artifacts' "usable standalone" narrows to the artifacts. Landing that ahead of the reference sweep would leave the constitution declaring a requirement while the per-step fallback sentences still tell hosts what to do without a runtime — a window in which the canonical source and the commands disagree.

Per §cross-spec-impact, [021](../021-runtime-boundary/spec.md) (which owns the opt-in invariant, its AC1 and AC2) and [029](../029-bootstrap-runtime-autowire/spec.md) (which owns the detection states) record the change in their own bodies and reopen to `in-progress` in the same commit.

### The release surface changes are independently landable

The `version` file, the publish gate, and the `.tar.gz` packaging touch only `runtime-release.yml` and the repo root. They can ship before anything else and are safe on their own — a `version` file nothing reads yet, and a gate that only fires on a partial matrix. Sequencing them first means the acquisition work is written against a release surface that already behaves the way it assumes.

### The crates.io publish needs the push CI on the tagged commit

`runtime-release.yml` calls `framework-checks.yml`, `generators.yml` and `runtime.yml` as jobs of its own run, through the `workflow_call:` trigger each declares beside its push and pull-request triggers, and `publish` needs all three (AC26; the spec's Resolved Question on it holds the decision and what it gives up). A called workflow runs on the caller's event (GitHub's reusing-workflow-configurations reference, fetched 2026-12-02: "the `github` context is always associated with the caller workflow"), so each runs on the tagged commit, and none of the three reads the ref, the event or the push's `before` (a search of the three files for `github.ref`, `github.event`, `github.sha`, `GITHUB_REF`, `GITHUB_SHA` and `.before` finds none, 2026-12-02), so each runs there the steps a push to `main` runs. `scripts/lint-release-ordering.sh` asserts it as its fifth property: each workflow is called by a job-level `uses: ./.github/workflows/<file>` in a job `publish` waits for, directly or through other jobs, as its fourth property follows the tag check. A calling job cannot set `timeout-minutes` (022's plan, Release workflow), so the called workflows' own jobs carry the bounds. The calls carry the release's framework self-audit (`framework-checks.yml`'s step (h)) and its `cargo audit` (`runtime.yml`'s `audit` job), so the run keeps no copy of either: its `audit` job runs the tag check alone, on a depth-1 checkout, since the check reads no history (`scripts/check-release-tag.sh` runs no `git`), and `acquire` needs `audit` and `build`.

### `fetch-archive`'s HTTP configuration is read once

`fetch-archive` still builds a client per call, because the SSRF pin is per URL (`resolve_to_addrs`, 022's `fetch-archive-dns-rebinding`). What that client reads is fixed at startup instead. `main` captures `ALL_PROXY`, `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY` and whether `REQUEST_METHOD` is set, beside the insecure-host allowlist, into `ProxyEnv`, which implements no `Debug` and is never formatted, since a proxy URL can carry credentials (022's plan names it `CFG-ENV-006`'s one sensitive value), and each build applies them as explicit reqwest proxies or turns proxies off, which stops reqwest's per-build environment read. Each captured proxy value is parsed when it is captured, and one that does not parse, or names a scheme other than `http` or `https`, refuses every fetch naming its variable with any credentials shown as `***` (`CFG-ENV-008`). On Linux and other non-Apple Unix, `main` captures `SSL_CERT_FILE` and `SSL_CERT_DIR` too, split as rustls-native-certs splits them, and the roots are loaded once per process, at the first fetch, from the captured paths (`load_certs_from_paths`) or, when neither is set, from the platform store through `load_native_certs`, which re-reads the two and finds them unset as the capture did (`CFG-ENV-001`), then passed through `tls_certs_only`; there the platform verifier was WebPKI over those same roots, so what is trusted does not change. The roots are held in a `OnceLock` (`SYSTEM_ROOTS`), whose `get_or_init` runs the load at most once even when fetches race, and every later fetch reads the same value. The rest of the transport is 022's: reqwest is built on rustls alone (`runtime/Cargo.toml`), which negotiates TLS 1.2 or 1.3 only, and the certificate and host name are validated (against those roots on Linux, by the operating system's verifier on Apple platforms and Windows); a URL that is not `https` is refused unless the operator lists its host in `DUCTUS_FETCH_ALLOW_INSECURE_HOSTS`, empty by default; and each fetch waits at most `FETCH_TIMEOUT` (30 s) for a response or any one read of its body, and `FETCH_DEADLINE` (600 s) in all (`runtime/src/primitives/fetch_archive.rs`). Through a proxy, the operator's proxy is the documented trust boundary. The certificate capture is proved by `runtime/tests/fetch_archive_cert_env_startup.rs`, which fails when `init_proxy_env` captures nothing (task 30); it changes the environment through the `temp-env` dev-dependency, since the crate forbids `unsafe_code` and `std::env::set_var` is unsafe. The decisions and their grounding in the locked sources are the scenario's (`scenarios/fetch-archive-reads-its-proxy-once.md`).

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `version` | Create | The repo-root SemVer pin, fetched directly in pre-flight (task 16 moved the read off the archive) |
| `.github/workflows/runtime-release.yml` | Modify | Publish gate on the complete asset set; assets as `.tar.gz`; no Windows target (task 34); the push CI called on the tagged commit, which `publish` needs (task 36), and no copy of the self-audit or `cargo audit` the calls run (048's review, 2026-12-02) |
| `.github/workflows/framework-checks.yml` | Rename | Was `markdown-only-pipeline.yml`, whose job asserted the retired opt-in invariant; `workflow_call:`, so the release run calls it (task 36) |
| `.github/workflows/generators.yml` | Modify | `workflow_call:`, so the release run calls it (task 36) |
| `scripts/lint-release-ordering.sh` | Modify | Its fifth property: `publish` waits for a job calling each push CI workflow (task 36) |
| `scripts/tests/test-lint-release-ordering.sh` | Modify | Cases P to T for the fifth property (task 36); its probes' `needs:` lines follow the workflow's |
| `.ductus/docs/agents/developing-ductus.md` | Modify | §Cutting a release: a tag publishes only once its run's push CI passes (task 36) |
| `specs/022-deterministic-runtime/plan.md`, `specs/022-deterministic-runtime/spec.md` | Modify | The release workflow's local reusable workflows and the jobs that set no `timeout-minutes`; the signpost back to AC26 (task 36); the release's `cargo audit` run by the called `runtime.yml` |
| `specs/026-framework-self-audit/spec.md`, `specs/026-framework-self-audit/plan.md`, `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`, `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`, `scripts/audit/check-zero.sh`, `scripts/audit/README.md` | Modify | The release's self-audit runs as `framework-checks.yml`'s step (h) in the called workflow, not in a release job of its own |
| `.github/workflows/runtime-acquisition.yml` | Create | Replacement: end-to-end acquisition on each runner platform |
| `framework/constitution.md` | Modify | §runtime-boundary principle 3 + Opt-in invariant; §text-first-artifacts narrowing |
| `framework/bootstrap/ductus.md` | Modify | Acquisition procedure, MCP shapes, detection states, permission seeds, gitignore block, Shared Files note |
| `framework/commands/*.md` | Modify | Remove every per-step markdown-only fallback instruction |
| `framework/migrations.toml` | Modify | Adopter migration entry rewriting the MCP command |
| `framework/migrations/runtime-store-path.md` | Create | That entry's procedure body (planned as `runtime-path-rewrite.md`; shipped under the registry id `runtime-store-path`) |
| `scripts/audit/version-agreement.sh` | Create | Self-audit family asserting `version`, `Cargo.toml` and the CHANGELOG agree; the tag is the release workflow's check |
| `scripts/audit/run-all.sh` | Modify | Register the new family |
| `README.md` | Modify | Drop the `PATH` install; correct the Windows cross-compilation claim |
| `.mcp.json` | Modify | This repo's own registration → the pointer |
| `.ductus/config.toml` | Modify | This repo's `[runtime]` key → its build output |
| `.gitignore` | Modify | `.ductus/bin/` entry |
| `specs/021-runtime-boundary/spec.md` | Modify | Record the amendment; reopen to `in-progress` |
| `specs/029-bootstrap-runtime-autowire/spec.md` | Modify | Record the collapsed detection states; reopen to `in-progress` |
| `AGENTS.md` | Modify | Replace the stale-binary gotcha with the `[runtime]` key workflow |
| `runtime/src/primitives/fetch_archive.rs` | Modify | Proxy variables applied from the startup capture; Linux roots loaded once; the proxy trust boundary stated (task 18) |
| `runtime/src/main.rs` | Modify | Capture the proxy variables at startup (task 18) |
| `runtime/src/primitives/mod.rs` | Modify | The `--*-json` path shown on one line and held to a staging directory (task 30) |
| `runtime/tests/fetch_archive_startup_env.rs` | Create | The binary-level proof that `main` captures the proxy variables; the named mutations' killing tests are library tests in `runtime/src/primitives/fetch_archive.rs` and `runtime/src/primitives/mod.rs` (task 30) |
| `runtime/tests/fetch_archive_cert_env_startup.rs` | Create | The certificate variables are read at startup, proved where the verifier reads them (task 30) |
| `framework/bootstrap/hooks/ductus-pre-commit` | Modify | The guard's probes bounded by a watchdog; the printable, bounded version echo (task 30) |
| `scripts/measure-replace-under-server.sh` | Create | The CI measurement of replacing the store and the pointer under a running server (tasks 29, 31); it spells step 6's per-run tempfile (048's review) |
| `.github/workflows/runtime.yml` | Modify | No job runs on Windows: the build-and-test matrix holds `ubuntu-latest` and `macos-latest`, and task 32's `windows-unelevated` job is gone (task 33); `workflow_call:`, so the release run calls it (task 36) |
| `runtime/Cargo.toml`, `runtime/Cargo.lock` | Modify | `rustls` and `rustls-native-certs` as direct dependencies, `webpki-root-certs` for tests (task 18), and `temp-env` as a dev-dependency (task 30). They and this plan's workflow changes come under the supply-chain commitments 022's plan states in its sections *Dependency pinning, provenance, and upgrades* and *`runtime.yml` CI workflow* (`BE-DEPS-001` to `005` and `007`) |
| `docs/runtime.md` | Modify | The environment-variable inventory: when each variable is read, and the proxy trust boundary (task 18); the four published targets (task 34) |
| `framework/bootstrap/govern.md` | Modify | The retired bootstrap path, kept byte-identical to `ductus.md` for pre-rename adopters' self-update until 049's AC14 made it a stub (`/ductus:audit` Family 21) |
| `runtime/README.md` | Modify | The four published targets named (task 34) |
| `runtime/src/schema/extensions.rs` | Modify | No Windows release target given as a reason (task 34); `ValidationError::OutOfBoundary` drops its unread `boundary` field (048's review) |

## Trade-offs

**One version per machine.** The store holds a single binary, so two projects pinned to different versions cannot both be correct simultaneously; whichever ran `/ductus` last wins until the other runs it. Rejected alternatives: a versioned store (`ductus-{version}`), which fixes coexistence at the cost of a store-layout change, an adopter migration and a pruning policy; and per-project binaries. Accepted because it is strictly better than the `PATH` behavior it replaces — ductus owns the path and every run corrects it — and because it is the only shape uniform across every agent.

**A gitignored artifact the repo cannot verify.** The pointer is per-contributor and outside version control, so nothing in CI proves an adopter's pointer is correct: no workflow reads an adopter project's `.ductus/bin/ductus` (a search of `.github/workflows/` for it finds none, 2026-12-02), and `runtime.yml` measures only the compare-and-repair on a scratch pointer (`scripts/measure-replace-under-server.sh`). Mitigated by making it cheap to repair: a missing or dangling pointer is the expected state of any un-bootstrapped checkout, and every `/ductus` run compares the pointer with the resolved binary and re-makes it without ceremony when it differs.

**Adoption is now gated on a download.** Firewalled, air-gapped, and unpublished-platform adopters move from *degraded* to *blocked* until they use the `[runtime]` supplied-binary key. This is the deliberate cost of the requirement; the mitigation is that the halt names the store path and the release URL, so the recovery is discoverable at the moment it is needed rather than in documentation the reader has not opened.

**A security-relevant sequence with no primitive behind it.** Download, checksum, extract, and install run as shell steps because the runtime is unavailable at that moment. The verification gate is therefore procedure rather than code, and its correctness depends on `ductus.md` being followed. Accepted as unavoidable; noted here so a later reader does not mistake it for an oversight.

**Pre-granting execution of a downloaded binary.** The permission seeds authorize running the store path without a prompt. Safe only because verification precedes it and a mismatch halts before anything is written — but it is a real widening of what the bootstrap may do unattended, and it is stated in the spec rather than buried in a settings template.

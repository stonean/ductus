---
spec: 048-govern-acquired-runtime
last-run: 2026-12-02T16:30:29Z
reviewed-against: 5e810e65f583789f5526b590313a79e76b1b6938
diff-base: f7f7835d24e11bc23afde4543c8adecb7be0ed34
must-violations: 0
should-violations: 0
low-confidence: 0
examined: 26
scope: 28
unread:
  - runtime/CHANGELOG.md
  - .ductus/reference/clarify.md
excluded: 781
contract-breaks: 0
skipped-passes: []
fix-rounds: 1
re-reads: 1
diff-checked: 0
not-re-read: 0
budget-stop: false
reviewed-digest:
  data-model.md: a444b33d436753905280c35f45402343224c3cb39f3d31c6fd3f60b5c2cb338b
  scenarios/fetch-archive-reads-its-proxy-once.md: 5f41bb63ddb854ca6f845fa7b7aa9b04f4c227b3c3834cc57ee127c1569c2e6d
  scenarios/pin-is-readable-when-acquisition-needs-it.md: 9ce0b58dd2e36d5b925f8f88c8ceb7b6a516d959d2887f2d612ebd9261e61879
  scenarios/pointer-follows-the-store.md: 7912073c505a3b5ddde56abf91cdb56c4d2103cd103ad3921d23bcc29c00b565
  scenarios/release-halves-publish-together.md: 5741e34475d6a8c376e9d83566ee65df18b4c37fc6242128f6a31b624ddd6803
  scenarios/retired-namespace-tools-are-off-limits.md: 5ef3496d8bdb180f65970682d1070cd217acd391127cfbf05fa8ffd7032be637
  scenarios/state-a-version-checks-the-pin.md: af9f474c87d09ad7ddb9f1433e04fc42574fe5f4900375268e2db3aaadeff389
  scenarios/state-b-continues-in-session.md: eaf650d5444e8d060e46a97668779bfcf648b086b77bb6ba881afca0759f947a
criteria-judged: 25
criteria-met: 25
criteria-verdicts:
  - label: AC1
    digest: 8225431240a65f1987cb8cf360c78de397c19d5223d04cde57bfbc473990ab55
  - label: AC2
    digest: 4aee012e0ec0cce84b42c5cc7f58c8213ff958465ce0a16a769dd96122f10174
  - label: AC3
    digest: 0b1239463a253872e95c73a1bc0f631b3d0363593530581f2ee40bc3687854f9
  - label: AC4
    digest: 9fb46eca93b1a5a2b7cdea9fe9030ee356ea1d8cfe3d46217aa8dd22ed7e6035
  - label: AC5
    digest: e3fa81a1c8ac8b5986c799b5d097f865a5c4101c2f340cbb3a6b220e79ba44bb
  - label: AC6
    digest: 69e3e8b60c25be2a2b843362f77da88c64caeaadd0bb6f408b335bc9a38247aa
  - label: AC7
    digest: 29132f1a8cefbbeb3ef3e8a43e87e8ec7c6cbf5473b00662f11799e2a90e4fdf
  - label: AC13
    digest: 093509e75c931ce9e2759a9ac027bc4de48f49abf2ebcebab7002b35f852c890
  - label: AC15
    digest: bbd81b47d1922f3c32e33a55393a1d6136a490cf6348137b851369aca0aaa56b
  - label: AC8
    digest: 5dcf70baedd36b0a69719e6d4b3e04ba0b3e550765fc687d401182172f990382
  - label: AC9
    digest: 7bb74ff68efc376ab915150e4c5e04612a07ddc165ddbce99f8498134dcd03b6
  - label: AC10
    digest: aeb725a8763ae68fe2c2196eb56bb18ff1f51dcb04e5ccde8ebc73fc57499b1b
  - label: AC11
    digest: f45b69d91326ebe56fd7d03828a1cf810c50c74fedec916f16133295358d3ead
  - label: AC16
    digest: bffd60b9527cf2ec159f70142615334e338508f0ca1a09ade44fcdca9afa8a23
  - label: AC18
    digest: 8cbb884c927c3e17b24b8dcaf3fe745a2267b809e5a7425b4e11b36f4288df06
  - label: AC19
    digest: ea91a2d9df38705a09468e934a07a464f5c84f013e8973fabaeea210f2e46c65
  - label: AC20
    digest: acda014acf01203bafc4f9cad2618c3f03e7c072c95a914fd2a63b8dc1b54e0c
  - label: AC21
    digest: af5cbf43b1c3a1b1a6da30849abcd718dfcde586379317ce6aecc79cfd6f6e0b
  - label: AC22
    digest: 745188383959c5df3966be4497f6ff7d19b8acad0e253b38e6c0010d9776f445
  - label: AC23
    digest: 76942b63792adaf9ede6dcad174da6d6a0c744e43b39fe4e10c2fb28ceb7c388
  - label: AC17
    digest: 6eb336bdc53add59590803a7fc78d8cbac65361ea9f0a5d5aa0c270f39cfe1bd
  - label: AC12
    digest: c61f57e704fc826719b0ab4e53e94bf8ec27dfec58ddba2a5d0e3224944e9a98
  - label: AC24
    digest: 0b05377f4b194de86bcc540dbeae02fa5c32192bda0b4dfbd66f970c650c715b
  - label: AC25
    digest: c33f509adff291eecc5db882582136ae53a23583c020930173d179d7bce0a88f
  - label: AC26
    digest: 0bbcb99ef412900e9a75f04415bd00e61620de45b15a96c0f08ebff4acc84ecd
blocking: false
dispositions:
  fixed: 6
  deferred: 0
  waived: 26
  undispositioned: 0
decisions:
  - key: "contract: prune-tasks' all + apply walk rewrites tasks.md before its status read can fail — `runtime/src/primitives/prune_tasks.rs:177`"
    outcome: deferred
    target: specs/041-task-pruning/tasks.md
    decided-at: 2026-09-30T16:32:54Z
    decided-by: andy@stone.dev
  - key: "test: the walker prune test's doc says the preview reports a missing plan without asserting it — `runtime/tests/walker.rs:829`"
    outcome: waived
    reason: prune_plan's a_missing_plan_is_reported_not_an_error pins that; the walker test's subject is the walk continuing
    decided-at: 2026-09-30T16:32:54Z
    decided-by: andy@stone.dev
  - key: "dead code: dispatch_primitive's gate-confirm arm is unreachable in production — `runtime/src/interpreter/mod.rs:1083`"
    outcome: waived
    reason: the registry-pin test requires every registry primitive to dispatch; removing the arm means exempting gate-confirm from that pin, a design change outside 048
    decided-at: 2026-09-30T16:32:54Z
    decided-by: andy@stone.dev
  - key: "reuse: the exec session report joins feature and scenario by hand beside SessionTarget::display — `runtime/src/interpreter/mod.rs:875`"
    outcome: waived
    reason: a SessionPeer is not a SessionTarget, and a shared helper for two three-line joins would be premature
    decided-at: 2026-09-30T16:32:54Z
    decided-by: andy@stone.dev
  - key: "errors: InvalidSlug and InvalidPath print a rejected value raw, a newline included — `runtime/src/primitives/mod.rs:332`"
    outcome: waived
    reason: the value reaches callers inside a JSON error envelope, which escapes it
    decided-at: 2026-09-30T16:32:54Z
    decided-by: andy@stone.dev
  - key: "inbox: an item's fix list predates 041's prune — `specs/inbox.md:31`"
    outcome: waived
    reason: /groom re-reads each item when it routes it; the inbox is not a live artifact
    decided-at: 2026-09-30T16:32:54Z
    decided-by: andy@stone.dev
  - key: "errors: rewrite-spec-links checks the path escape before the name grammar, so a `to` failing both is refused as InvalidPath — `runtime/src/primitives/rewrite_spec_links.rs`"
    outcome: waived
    reason: contrived input; refused before any write either way, and the error names the more serious defect, the escape
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: "concurrency: the read-all-then-write phase widens the window in which another session's edit between read and write is overwritten — `runtime/src/primitives/rewrite_spec_links.rs`"
    outcome: waived
    reason: "contrived timing: reading the 656 spec-root markdown files takes about 0.02 s; BE-TXN-002 concerns a service's persisted state, and §concurrent-features says sessions in one tree are not isolated from each other's edits"
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: "ci: lint-release-ordering.sh accepts a tag-check step with `if: false` or `continue-on-error: true` and a publish with `if: always()`, and refuses a check inside publish — `scripts/lint-release-ordering.sh`"
    outcome: waived
    reason: "contrived: each accepted form is a deliberate disabling edit, not the reasonable-looking edit the lint exists for, and a condition it cannot evaluate would still pass an extended lint"
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: "robustness: check-release-tag.sh strips all whitespace from `version`, so a two-line file collapses — `scripts/check-release-tag.sh`"
    outcome: waived
    reason: the collapsed value refuses every real tag, and Family 20 names the extra line in the same audit job publish needs, so nothing publishes and the cause is reported
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: "bug: since ced8c7ca a linked spec root is listed in `skipped` as not followed while its files are rewritten (walkdir reports the followed root entry as a link), so examined-and-nothing-pointed-here can never be reported — `runtime/src/primitives/rewrite_spec_links.rs`"
    outcome: deferred
    target: specs/051-branch-scoped-spec-numbering/tasks.md
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: "doc: the reason a spec-root link is not rewritten, that the write would turn it into a copy, holds for a file link only, not a directory link — `runtime/src/primitives/rewrite_spec_links.rs`"
    outcome: deferred
    target: specs/051-branch-scoped-spec-numbering/tasks.md
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: "doc: the fold reference's stop clause after the new symlink sentence reads as being about a symbolic link — `framework/reference/fold.md`"
    outcome: deferred
    target: specs/051-branch-scoped-spec-numbering/tasks.md
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: "bug: check-orphaned-references reads a trailing-star glob as a missing path — `runtime/src/primitives/check_orphaned_references.rs`"
    outcome: waived
    reason: predates the window; a loud false finding, not a miss; no instance exists; the fix is not mechanical because bold-wrapped paths rely on the trim
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: "robustness: check-orphaned-references would block on a FIFO at a referrer path — `runtime/src/primitives/check_orphaned_references.rs`"
    outcome: waived
    reason: contrived input
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: "robustness: is_path_char is ASCII-only — `runtime/src/primitives/check_orphaned_references.rs`"
    outcome: waived
    reason: the names the check matches are ASCII by grammar; predates the window
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: "claim: 021 AC7(d) and spec.md:94 still say a graceful-fallback pattern — `specs/021-runtime-boundary/spec.md`"
    outcome: waived
    reason: the pointer is the command's fallback declaration, as 021's plan says; nothing became untrue
    decided-at: 2026-10-29T23:33:22Z
    decided-by: andy@stone.dev
  - key: other — a non-UTF-8 proxy variable reads as unset, so that scheme's fetches go direct — `runtime/src/primitives/fetch_archive.rs`
    outcome: waived
    reason: "Owner, 2026-11-12 (048 tasks.md task 30): contrived, the fix reaching every proxy read."
    decided-at: 2026-11-13T14:31:31Z
    decided-by: andy@stone.dev
  - key: convention — the bootstrap interpolates {tempdir} unquoted, so a TMPDIR holding whitespace splits the operands — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: "Owner, 2026-11-12 (048 tasks.md task 30): the plan states that a TMPDIR holding whitespace is unsupported."
    decided-at: 2026-11-13T14:31:31Z
    decided-by: andy@stone.dev
  - key: bug — a hung probe or a failed mktemp halts the hook with 'It has no <primitive> subcommand', naming the wrong cause — `framework/bootstrap/hooks/ductus-pre-commit`
    outcome: waived
    reason: "By design: the hook reads a probe its watchdog ended as a failed probe, as its comment says, and halts either way naming the binary and its --version; a message per cause is a new branch and test, not a mechanical fix."
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: other — State A's pointer check adds a restart notice for any re-make, a missing or dangling pointer included — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: The extra restart is the conservative direction and never leaves a stale server running; telling the cases apart would rest on how the live server was spawned, which the procedure cannot see.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: "other — nothing fails if the pointer procedure regresses: its one automated artifact is the measurement script, which never fails on an outcome — `scripts/measure-replace-under-server.sh`"
    outcome: waived
    reason: Pointer materialization is host-executed procedure prose, which no unit test can run; its composition test is the real adopter bootstrap the release program owes, and runtime.yml's measurement for Windows.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: convention — the measurement harness passes certutil a cygpath -w path where the procedure passes the Git Bash path — `scripts/measure-replace-under-server.sh`
    outcome: waived
    reason: Git Bash converts a POSIX path argument for a native program itself, so cygpath -w is the conversion the procedure's spelling already gets; the case difference is fixed in the procedure.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: other — the pointer's recorded rationale lost the Claude ${VAR} alternative when the Auggie, Antigravity and OpenCode sweep deleted its Resolved Question — `specs/048-govern-acquired-runtime/spec.md`
    outcome: waived
    reason: The pointer stays the one path Claude's .mcp.json, Pi's bridge, the hook and State B's CLI calls all name; whether Claude's ${VAR} expansion should replace it there is a design change outside this review.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: convention — HostRow::CommandOrSkill and the Command/skill path row label still name skills no remaining agent has — `runtime/src/primitives/host_config.rs`
    outcome: waived
    reason: "Naming only: the variant carries both remaining agents' command paths, and a rename touches the runtime and its tests for no behavior."
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: other — three migration procedures and runtime-store-path's target_paths were edited in place rather than by an ordered new entry — `framework/migrations.toml`
    outcome: waived
    reason: The edits removed only the dropped agents' paths, which no supported adopter has, so nothing an adopter who already ran them needs is lost.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: other — the constitution is 49,969 bytes of its 50,000-byte ceiling — `framework/constitution.md`
    outcome: waived
    reason: It is within the ceiling scripts/lint-governing-size.sh holds, and the next addition retires a rule instead, as spec 072 intends.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: convention — DUCTUS_FETCH_ALLOW_INSECURE_HOSTS reads a non-UTF-8 value as an empty allowlist — `runtime/src/primitives/fetch_archive.rs`
    outcome: waived
    reason: It fails closed, exempting no host, the class of the proxy read the owner waived on 2026-11-12.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: security — DUCTUS_FETCH_ALLOW_INSECURE_HOSTS lets an operator reach a named host over plain http — `runtime/src/primitives/fetch_archive.rs`
    outcome: waived
    reason: An opt-in escape hatch an operator sets, documented in docs/runtime.md and 022's scenarios, that predates this window.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: convention — the release workflow's retry honors Retry-After only as seconds and keeps every redirect hop's headers — `.github/workflows/runtime-release.yml`
    outcome: waived
    reason: BE-RETRY-003's hint is advisory and the comment states the seconds-only form; tail reads the last header written, the final hop's when it carries one.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: other — Screen::new's Proxy::all filter changes no fetch's outcome, since run refuses a fetch whose proxy parse failed — `runtime/src/primitives/fetch_archive.rs`
    outcome: waived
    reason: A unit test, only_named_proxies_reqwest_accepts_are_exempt, builds a Screen from a rejected proxy and pins the filter, which keeps the screen right whatever order run checks in.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: other — CFG-ENV-008 and CFG-ENV-001 are met by owner decisions recorded in the proxy-once scenario, not by the code's shape — `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md`
    outcome: waived
    reason: Those decisions are the scenario's Resolved Questions, which the code implements; nothing is outstanding.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: other — whether Pi's shell tool applies the {probe-timeout} the bootstrap sets on every --version probe is unverified — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: The bootstrap names the bound and how a host applies it, as BE-TIMEOUT-001 asks of a design; how one host's shell tool honors a timeout is that host's behavior, which the bootstrap cannot change.
    decided-at: 2026-11-13T14:31:31Z
    decided-by: rule
  - key: security — the runtime archive's `.sha256` sidecar is fetched from the same release as the archive, so Branch 2 step 5 catches corruption and a swapped archive only while the sidecar is untouched; no signature or provenance attestation is checked — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: the spec's Resolved Questions make the sidecar digest the acquisition gate, and SEC-DEPS-001 asks for a checksum the build verifies, which the step does; an independent signature would be a new requirement outside this review
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: security — the self-update check overwrites the installed command from `{tempdir}/ductus.md.upstream` and the framework archive installs commands and `.githooks/ductus-pre-commit`, all fetched over verified TLS with no digest and selected by `main` or a release tag, and `data-model.md` says `install.sh` is piped to `sh` with no sidecar — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: documented design (061's source resolution; GitHub's source tarballs carry no sidecar; `data-model.md` records a post-release byte comparison for `install.sh`), and SEC-DEPS-001 governs a project's own build inputs, not the adoption procedure
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: security — the Claude seed keeps `.exe` twins (`Bash(.ductus/bin/ductus.exe fetch-archive *)` and eleven more subcommands, `Bash(chmod +x ~/.ductus/bin/ductus.exe)`) that run a repo-relative path no step creates, compares or re-makes on Linux or macOS, so a tracked `.ductus/bin/ductus.exe` would run unprompted if an agent were steered to call it — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: owner decision of 2026-11-19 recorded in 048's Resolved Question on Windows support keeps the twins for a `[runtime] path` Windows user and for `runtime-probe-parity.sh`
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: security — MCP wiring leaves an existing `ductus` entry byte-unchanged whatever its `command` names, so a `.mcp.json` entry pointing at another binary is reported as already registered — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: AC5 requires additive, no-clobber merging, the `runtime-store-path` migration rewrites the bare pre-048 command, and the host's own approval of a project MCP server gates what it spawns
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: "security: `publish` sets `CARGO_REGISTRY_TOKEN` in the environment of `cargo publish --locked`, whose verification build runs every dependency's build script and proc macro with the token in its environment; the lockfile and `cargo-audit` gate bound the exposure but nothing scopes it. — `.github/workflows/runtime-release.yml`"
    outcome: waived
    reason: no loaded rule reaches a CI secret's exposure to build code (`BE-DATA-003` asks only for runtime sourcing, which the step-scoped `env` meets); the dependency set is pinned by `Cargo.lock`, gated by `cargo-audit` before `publish`, and the pipeline's own machinery is not what this review's spec changed (AGENTS.md waives such observations).
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: "security: the release's `.sha256` sidecars sit beside the archives in the same release and carry no signature or build-provenance attestation, so acquisition's digest check detects corruption but not replacement of an asset by whoever can write the release. — `.github/workflows/runtime-release.yml`"
    outcome: waived
    reason: constitution §runtime-boundary's acquisition invariant and 048's acquisition contract specify digest verification against the sidecar, no loaded rule requires publisher signing of a release asset (`BE-DEPS-004` governs registry dependencies), and adding attestation is a design change outside this window.
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: "other — the bootstrap keeps 12 `.exe` seed twins and the store probe's `.exe` forms though no workflow publishes or fills a Windows store; kept by the owner's 2026-11-19 decision recorded in `spec.md`'s Resolved Question \"Is Windows a supported platform?\" and held by `runtime-probe-parity.sh` — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: "owner decision 2026-11-19, recorded in 048's Resolved Question \"Is Windows a supported platform?\": the `.exe` twins stay for a `[runtime] path` user and `runtime-probe-parity.sh` requires the probe's twin"
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: "perf: the `lint` job and the ubuntu leg of `build-and-test` in `runtime.yml` share one `actions/cache` key (`runner.os` plus the `Cargo.lock` hash), so whichever finishes first saves `runtime/target` and the other's save is skipped — `.github/workflows/runtime.yml`"
    outcome: waived
    reason: benign, the cache is only an accelerator and every step passes on a cold cache; splitting keys would double stored target directories for no correctness gain
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: "other: `runtime-acquisition.yml`, which `verify-published` calls straight after `release-assets`, fetches with no retry, although `verify-installer`'s comment documents that a just-uploaded asset can answer 404 for a brief window — `.github/workflows/runtime-acquisition.yml`"
    outcome: waived
    reason: both jobs gate nothing, the last five release runs (`ductus-v0.59.7` to `ductus-v0.59.11`) passed, and the documented recovery is a manual re-run or `workflow_dispatch`; adding a retry loop here is a design change owned by 048's release scenario
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: "other: the same verify, list, extract, install and `--version` probe sequence is written out in `runtime-release.yml` `acquire`, `runtime-acquisition.yml` and (as a packaging probe) `runtime.yml`, so a change to Branch 2 of the bootstrap must be applied in each — `.github/workflows/runtime-acquisition.yml`"
    outcome: waived
    reason: the acquisition workflow's header states it is the executable copy of the bootstrap sequence, `acquire` reads staged artifacts where the other fetches the published URL, and `verify-published` already reuses the workflow by `workflow_call` rather than restating it
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: "convention: the shipped hook falls back to a bare `ductus` on PATH after `.ductus/bin/ductus`, while 048's Resolved Question rejects PATH as any fallback; it only widens where a hand-installed binary is found and no document tells anyone to install onto PATH, so AC12 is not touched — `framework/bootstrap/hooks/ductus-pre-commit`"
    outcome: waived
    reason: the hook is out of this run's scope, its comment says the PATH lookup is for a hand-installed binary only, and the Resolved Question governs what /ductus acquires and registers, not a hook's lookup
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: other — no Windows run has had a host write State B's --*-json files into {tempdir}, which the CLI must find inside a staging directory — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: "No published or tested platform is Windows since AC25 (owner decisions 2026-11-17 and 2026-11-18, 048's Resolved Question \"Is Windows a supported platform?\"), and the owner decided not to run a real Windows agent session; the CLI's staging-directory check itself is driven on the published platforms. The deferral lapsed with that session's task."
    decided-at: 2026-11-19T13:57:32Z
    decided-by: rule
  - key: "convention: Permission Setup's closing rationale against a prompt on every bootstrap stands beside the Windows configured binary's per-run digest prompt — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: "the agent's recommendation, adopted by the operator, 2026-11-21: that prompt over a trailing wildcard or no entry, and the same paragraph states it"
    decided-at: 2026-11-22T04:36:06Z
    decided-by: rule
  - key: "other: the pinned certutil -hashfile .ductus/bin/ductus.exe SHA256, a Git Bash relative path, is unmeasured on Windows, where the measurement harness passes a cygpath -w path — `framework/bootstrap/ductus.md`"
    outcome: waived
    reason: the procedure passed Git Bash paths to certutil before this change too, and no Windows runner exists since 048's AC25 (owner, 2026-11-19)
    decided-at: 2026-11-22T04:36:06Z
    decided-by: rule
  - key: "bug: mid_wildcard does not flag a pattern whose first token is a wildcard, such as Bash(* ls) — `scripts/audit/permission-wildcard-position.sh`"
    outcome: waived
    reason: the predicate predates this change and serves both subjects, and no allow entry either set ships has that shape
    decided-at: 2026-11-22T04:36:06Z
    decided-by: rule
  - key: "other: Family 29's seed parse is a third copy of the Agent Registry row read that Families 32c and 14 also carry — `scripts/audit/permission-wildcard-position.sh`"
    outcome: waived
    reason: each family is a standalone script by the audit contract and lib.sh holds bash helpers only, so a shared reader is a new surface rather than a mechanical fix; a broken parse reports findings, never a pass
    decided-at: 2026-11-22T04:36:06Z
    decided-by: rule
  - key: convention — tasks.md task 28's handoff prose dates from 2026-10-30 and names tasks, a scratch file and a blocking count the tree no longer holds — `specs/048-govern-acquired-runtime/tasks.md`
    outcome: waived
    reason: tasks.md is ephemeral, and task 28 is the closing task this review completes; no gate, criterion or later reader acts on its prose
    decided-at: 2026-12-02T16:30:29Z
    decided-by: rule
  - key: other — the State B notice lists no form for a run whose MCP file is not valid JSON, so its wiring was skipped; the Closing restart's skipped-wiring variant covers that run — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: the Closing restart's skipped-wiring variant in framework/bootstrap/ductus-procedure.md says the registration was skipped and names the file, and the State B notice rides that message, so what the operator reads is correct; a form in the notice list would only repeat it
    decided-at: 2026-12-02T16:30:29Z
    decided-by: rule
  - key: security — the per-language .gitignore step appends github/gitignore's main-branch template with no pin or digest — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: the step is the bootstrap's documented per-language template fetch, which has no tool equivalent, HTTPS-only and bounded with a validated language name; its content is ignore patterns, not code, the documented class of the stored self-update and archive fetches, and pinning it is a new requirement outside 048
    decided-at: 2026-12-02T16:30:29Z
    decided-by: rule
  - key: perf — Pointer materialization step 2 computes the two SHA-256 digests in two calls where one shasum or sha256sum call with both operands prints both — `framework/bootstrap/ductus.md`
    outcome: waived
    reason: the two calls are what Permission Setup counts and what Windows' certutil, which takes one file, still needs; folding the other forms into one call changes the procedure's step and its stated counts, a procedure change rather than a mechanical fix
    decided-at: 2026-12-02T16:30:29Z
    decided-by: rule
  - key: "perf: `runtime-release.yml` compiles `cargo-zigbuild` and `cargo-cyclonedx` with `cargo install` on every tag run, while the called `runtime.yml`'s `audit` job takes `cargo-audit` prebuilt for the stated reason that a cargo install dominates wall-clock — `.github/workflows/runtime-release.yml`"
    outcome: waived
    reason: both jobs run only on a tag push and sit inside their timeout-minutes bounds (35 and 10); they are not a hot path, and the pins are exact (--version, hash-checked ziglang)
    decided-at: 2026-12-02T16:30:29Z
    decided-by: rule
---

# Review — 048-govern-acquired-runtime

## Summary

The window runs from `f7f7835d` (where 048's last review ended, base-source last-review) to `5e810e65`. It holds 28 scope entries; the record's own file is not one of them.

The passes read 26 of the 28 whole: the 25 others resolved at `95f3c58f`, `runtime/CHANGELOG.md` aside, and `scripts/audit/check-zero.sh`, which the run's fix brought into scope. Part C also read the record this run replaces, whole.

Two entries are unread:

- `runtime/CHANGELOG.md` was read at its window diff only: lines 1 to 780 of 1,235, covering the `[Unreleased]` entry, `[0.66.0]`, `[0.65.1]` and the start of `[0.65.0]`. Its released history is published notes that stay as written.
- `.ductus/reference/clarify.md` is generated from `framework/reference/clarify.md`, which part B read whole, by `scripts/gen-claude-commands.sh`, re-run this run. It is identical to its source apart from the `{project}` substitution.

Three paths were deleted since the base, so no pass could read them: `docs/developing-ductus.md`, `runtime/src/primitives/classify_spec_edit.rs` and `runtime/tests/golden/derive-generators/refs-wrong-root-rejected.md`.

The passes ran in three parts by behaviour: release gating, the bootstrap and governing documents, and 048's artifacts. Each part read all five loaded rule files whole (231,962 bytes), ran every pass, and re-ran them over the fix diff. Two criteria parts judged the criteria: 25 of 25 met. There is no rule finding.

The owner made two decisions this run, each the agent's recommendation adopted by the operator, 2026-12-02:

- The release run keeps no copy of the framework self-audit or `cargo audit` that AC26's push-CI calls now run. This is fixed in `5e810e65`, with a sweep of 022's and 026's artifacts, which those specs' directories hold.
- Outside this record, the weekly currency check fails on a warning-class advisory (`07277363`, a chore the project review clears).

Named here and recorded nowhere, as outside this scope:

- `framework/bootstrap/hooks/ductus-pre-commit` and `ductus-pre-push` fall back to a `ductus` on PATH after the pointer.
- The sweep's first pass missed one sentence of 022's plan; it is fixed in `5e810e65`.

Dropped as no defect:

- `.ductus/docs/agents/developing-ductus.md`'s 232,805-byte figure, which re-derives exactly at its own date (`0a1e673b`).
- A stricter reading of AC17, whose criterion leaves the bootstrap's shell specifications standing.

Not re-derived:

- the Windows runs and jobs that `spec.md` §Edge Cases and two scenarios cite;
- Claude Code's permission matching;
- pi's flags;
- curl's refusal of an http redirect hop under `--proto`;
- the sources the rule files cite.

1 fix round(s): 1 re-read, 0 diff-checked, 0 exempt, 0 not re-read.

40 of 587 commits in the window left a path to no spec.

25 of 25 acceptance criteria judged met.

## MUST violations (blocking)

*None.*

## SHOULD violations (advisory)

*None.*

## Low-confidence findings

*None.*

## Waived findings

*None.*

## Deferred findings

*None.*

## Acceptance criteria

- AC1 — met: `framework/bootstrap/ductus.md` Runtime acquisition Branch 2 steps 3 to 7: a four-row triple table with no Windows row, archive and sidecar fetch, digest check, a one-member `tar` extract, `cp` then `mv -f` into the store, `chmod +x`, re-probe; a Windows host halts under Failure naming `[runtime] path`; the acquisition itself is driven by AC11's jobs
- AC2 — met: `framework/templates/project/gitignore` holds `/.ductus/bin/`; driven: a fresh repository with it as `.gitignore` and a binary at `.ductus/bin/ductus` lists no `.ductus/bin` path under `git status --porcelain -uall`
- AC3 — met: `framework/bootstrap/ductus.md` Branch 2 step 5 compares the sidecar digest with the computed one before step 6 installs anything, and Failure writes nothing to the store or the pointer and names both digests; read, the mismatch path not executed
- AC4 — met: `framework/bootstrap/ductus.md` Runtime acquisition Failure halts naming the store path, the `[runtime]` key and the release URL, for a network failure, an unpublished asset, a missing sidecar and an unwritable home
- AC5 — met: `framework/bootstrap/ductus.md` MCP wiring adds the `ductus` entry naming `.ductus/bin/ductus` with `mcp` as its argument, preserving every other server and top-level key, and never touches invalid JSON; this repository's `.mcp.json` holds exactly that and no absolute path
- AC6 — met: `framework/bootstrap/ductus.md` Branch 2 step 2: a store `--version` reporting the pin means no download, and step 6's install is reached only on another version or none
- AC7 — met: `framework/bootstrap/ductus.md` Branch 2 step 6 installs by a per-run tempfile then `mv -f`, then `chmod +x`; `scripts/measure-replace-under-server.sh`, driven on macOS (exit 0), shows the server alive after the replace, and `runtime.yml` runs it on Linux; the State B runtime line reports the installed version
- AC13 — met: `framework/bootstrap/ductus.md` Pointer materialization compares digests on every run, re-makes a missing, dangling or differing pointer and halts on one still differing; `scripts/measure-replace-under-server.sh`, driven on macOS: a stale copy compares different, a current one equal, and a repair under a running server ends equal
- AC15 — met: `version`, `runtime/Cargo.toml`, the newest `runtime/CHANGELOG.md` heading and the newest tag all read 0.66.0; `scripts/audit/version-agreement.sh` exits 0, `scripts/tests/test-check-release-tag.sh` passes, and `runtime-release.yml` job `audit` runs `scripts/check-release-tag.sh`, which `publish` needs
- AC8 — met: `framework/migrations.toml` entry `runtime-store-path` and `framework/migrations/runtime-store-path.md` rewrite `mcpServers.ductus.command` to `.ductus/bin/ductus` and exit silently when it is already a path; `scripts/audit/migration-coverage.sh` passes
- AC9 — met: `framework/bootstrap/ductus.md` Detection mechanism probes `~/.ductus/bin/ductus --version`, not PATH, and the Claude seed grants that probe and its `.exe` twin; `scripts/audit/runtime-probe-parity.sh` exits 0
- AC10 — met: `framework/bootstrap/ductus.md` State B steps 1 to 5 acquire, make the pointer, wire MCP and add the tool permission, then run each remaining primitive through the CLI at the pointer, all 16 seeded; the Closing restart in `framework/bootstrap/ductus-procedure.md` hands over to the tool surface; not driven end to end
- AC11 — met: `.github/workflows/runtime-release.yml` job `acquire` and `.github/workflows/runtime-acquisition.yml` job `acquire` verify the sidecar, list then extract the archive and run `--version` against the pin on each of the four targets, failing on any step; no job asserts a pipeline cycle with the binary absent; 0.66.0's and 0.65.1's runs show every acquire leg green
- AC16 — met: `framework/constitution.md` §runtime-boundary principle 3 and its Acquisition invariant state the requirement, and §text-first-artifacts limits standalone use to the artifacts; a search of 895 markdown files read 75 matches, none stating in the present tense that the runtime is optional
- AC18 — met: `framework/bootstrap/ductus.md` Runtime acquisition Branch 1: no download and nothing written to the store; a version that differs from the pin warns and continues with the configured binary; a missing or non-executable path halts
- AC19 — met: `.ductus/config.toml` sets `[runtime] path` to `runtime/target/release/ductus`, a binary built 2026-12-02, and `.mcp.json` names the pointer
- AC20 — met: `.github/workflows/runtime-release.yml` job `release-assets` asserts the `REQUIRED_TARGETS` set of four archives and sidecars before uploading, and job `build` keeps `fail-fast: false`; 0.66.0's run built four legs
- AC21 — met: `README.md` names no Windows binary (its one Windows line is a host supplying `[runtime] path`), and `docs/runtime.md` lists exactly the four published targets
- AC22 — met: `framework/bootstrap/ductus.md` Claude seed grants both `mkdir` forms, `shasum *`, `sha256sum *`, the `certutil` digest and the store `--version` probe, and no `cp`, `mv`, `ln`, `curl` or `tar`; Permission Setup states those prompt; `scripts/audit/permission-entry-shape.sh` and `scripts/audit/permission-wildcard-position.sh` exit 0
- AC23 — met: `.github/workflows/runtime-release.yml` job `build` packages a `.tar.gz` and its sidecar for each of the four targets; no `.zip`, `unzip` or `Expand-Archive` in `framework/`, `scripts/`, `runtime/src`, `install.sh`, `README.md`, `docs/` or `.github/`
- AC17 — met: searched `framework/commands/*.md` (17 files), `framework/bootstrap/ductus.md` and `framework/bootstrap/ductus-procedure.md`: 0 per-step no-runtime fallbacks, and each command's host line says to stop without the server; the bootstrap's own shell specifications, which AC17 leaves standing, remain
- AC12 — met: searched `framework/` (88 files), `README.md`, `docs/` and `install.sh` for PATH-install phrasing and a bare `ductus` MCP command: 9 PATH matches read, none an install instruction, and 0 bare registrations; `README.md` says PATH is not consulted
- AC24 — met: `specs/021-runtime-boundary/spec.md` and `specs/029-bootstrap-runtime-autowire/spec.md`, both done, carry 048's signpost and record the change; no other done spec states that the runtime is optional
- AC25 — met: no workflow under `.github/workflows/` names a Windows runner or target (all six searched), the build and acquire matrices and `REQUIRED_TARGETS` hold four triples, and the triple table in `framework/bootstrap/ductus.md` has no Windows row; `actionlint` exits 0
- AC26 — met: `.github/workflows/runtime-release.yml` jobs `framework-checks`, `generators` and `runtime` call their workflows, each declaring `workflow_call:`, and `publish` needs all three; `scripts/lint-release-ordering.sh` exits 0 and its test passes cases P to T; in a clone, dropping each call from `publish` makes the lint fail; no tag run has exercised it yet

## Observations

- security — the runtime archive's `.sha256` sidecar is fetched from the same release as the archive, so Branch 2 step 5 catches corruption and a swapped archive only while the sidecar is untouched; no signature or provenance attestation is checked — `framework/bootstrap/ductus.md` — **waived**: the spec's Resolved Questions make the sidecar digest the acquisition gate, and SEC-DEPS-001 asks for a checksum the build verifies, which the step does; an independent signature would be a new requirement outside this review (decided by the rule)
- security — the self-update check overwrites the installed command from `{tempdir}/ductus.md.upstream` and the framework archive installs commands and `.githooks/ductus-pre-commit`, all fetched over verified TLS with no digest and selected by `main` or a release tag, and `data-model.md` says `install.sh` is piped to `sh` with no sidecar — `framework/bootstrap/ductus.md` — **waived**: documented design (061's source resolution; GitHub's source tarballs carry no sidecar; `data-model.md` records a post-release byte comparison for `install.sh`), and SEC-DEPS-001 governs a project's own build inputs, not the adoption procedure (decided by the rule)
- security — the Claude seed keeps `.exe` twins (`Bash(.ductus/bin/ductus.exe fetch-archive *)` and eleven more subcommands, `Bash(chmod +x ~/.ductus/bin/ductus.exe)`) that run a repo-relative path no step creates, compares or re-makes on Linux or macOS, so a tracked `.ductus/bin/ductus.exe` would run unprompted if an agent were steered to call it — `framework/bootstrap/ductus.md` — **waived**: owner decision of 2026-11-19 recorded in 048's Resolved Question on Windows support keeps the twins for a `[runtime] path` Windows user and for `runtime-probe-parity.sh` (decided by the rule)
- security — MCP wiring leaves an existing `ductus` entry byte-unchanged whatever its `command` names, so a `.mcp.json` entry pointing at another binary is reported as already registered — `framework/bootstrap/ductus.md` — **waived**: AC5 requires additive, no-clobber merging, the `runtime-store-path` migration rewrites the bare pre-048 command, and the host's own approval of a project MCP server gates what it spawns (decided by the rule)
- security: `publish` sets `CARGO_REGISTRY_TOKEN` in the environment of `cargo publish --locked`, whose verification build runs every dependency's build script and proc macro with the token in its environment; the lockfile and `cargo-audit` gate bound the exposure but nothing scopes it. — `.github/workflows/runtime-release.yml` — **waived**: no loaded rule reaches a CI secret's exposure to build code (`BE-DATA-003` asks only for runtime sourcing, which the step-scoped `env` meets); the dependency set is pinned by `Cargo.lock`, gated by `cargo-audit` before `publish`, and the pipeline's own machinery is not what this review's spec changed (AGENTS.md waives such observations). (decided by the rule)
- security: the release's `.sha256` sidecars sit beside the archives in the same release and carry no signature or build-provenance attestation, so acquisition's digest check detects corruption but not replacement of an asset by whoever can write the release. — `.github/workflows/runtime-release.yml` — **waived**: constitution §runtime-boundary's acquisition invariant and 048's acquisition contract specify digest verification against the sidecar, no loaded rule requires publisher signing of a release asset (`BE-DEPS-004` governs registry dependencies), and adding attestation is a design change outside this window. (decided by the rule)
- security — the per-language .gitignore step appends github/gitignore's main-branch template with no pin or digest — `framework/bootstrap/ductus.md` — **waived**: the step is the bootstrap's documented per-language template fetch, which has no tool equivalent, HTTPS-only and bounded with a validated language name; its content is ignore patterns, not code, the documented class of the stored self-update and archive fetches, and pinning it is a new requirement outside 048 (decided by the rule)
- ci: lint-release-ordering.sh accepts a tag-check step with `if: false` or `continue-on-error: true` and a publish with `if: always()`, and refuses a check inside publish — `scripts/lint-release-ordering.sh` — **waived**: contrived: each accepted form is a deliberate disabling edit, not the reasonable-looking edit the lint exists for, and a condition it cannot evaluate would still pass an extended lint
- convention — the bootstrap interpolates {tempdir} unquoted, so a TMPDIR holding whitespace splits the operands — `framework/bootstrap/ductus.md` — **waived**: Owner, 2026-11-12 (048 tasks.md task 30): the plan states that a TMPDIR holding whitespace is unsupported.
- other — State A's pointer check adds a restart notice for any re-make, a missing or dangling pointer included — `framework/bootstrap/ductus.md` — **waived**: The extra restart is the conservative direction and never leaves a stale server running; telling the cases apart would rest on how the live server was spawned, which the procedure cannot see. (decided by the rule)
- other — the pointer's recorded rationale lost the Claude ${VAR} alternative when the Auggie, Antigravity and OpenCode sweep deleted its Resolved Question — `specs/048-govern-acquired-runtime/spec.md` — **waived**: The pointer stays the one path Claude's .mcp.json, Pi's bridge, the hook and State B's CLI calls all name; whether Claude's ${VAR} expansion should replace it there is a design change outside this review. (decided by the rule)
- other — the constitution is 49,969 bytes of its 50,000-byte ceiling — `framework/constitution.md` — **waived**: It is within the ceiling scripts/lint-governing-size.sh holds, and the next addition retires a rule instead, as spec 072 intends. (decided by the rule)
- convention — the release workflow's retry honors Retry-After only as seconds and keeps every redirect hop's headers — `.github/workflows/runtime-release.yml` — **waived**: BE-RETRY-003's hint is advisory and the comment states the seconds-only form; tail reads the last header written, the final hop's when it carries one. (decided by the rule)
- other — CFG-ENV-008 and CFG-ENV-001 are met by owner decisions recorded in the proxy-once scenario, not by the code's shape — `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md` — **waived**: Those decisions are the scenario's Resolved Questions, which the code implements; nothing is outstanding. (decided by the rule)
- other — whether Pi's shell tool applies the {probe-timeout} the bootstrap sets on every --version probe is unverified — `framework/bootstrap/ductus.md` — **waived**: The bootstrap names the bound and how a host applies it, as BE-TIMEOUT-001 asks of a design; how one host's shell tool honors a timeout is that host's behavior, which the bootstrap cannot change. (decided by the rule)
- other — the bootstrap keeps 12 `.exe` seed twins and the store probe's `.exe` forms though no workflow publishes or fills a Windows store; kept by the owner's 2026-11-19 decision recorded in `spec.md`'s Resolved Question "Is Windows a supported platform?" and held by `runtime-probe-parity.sh` — `framework/bootstrap/ductus.md` — **waived**: owner decision 2026-11-19, recorded in 048's Resolved Question "Is Windows a supported platform?": the `.exe` twins stay for a `[runtime] path` user and `runtime-probe-parity.sh` requires the probe's twin (decided by the rule)
- perf: the `lint` job and the ubuntu leg of `build-and-test` in `runtime.yml` share one `actions/cache` key (`runner.os` plus the `Cargo.lock` hash), so whichever finishes first saves `runtime/target` and the other's save is skipped — `.github/workflows/runtime.yml` — **waived**: benign, the cache is only an accelerator and every step passes on a cold cache; splitting keys would double stored target directories for no correctness gain (decided by the rule)
- other — no Windows run has had a host write State B's --*-json files into {tempdir}, which the CLI must find inside a staging directory — `framework/bootstrap/ductus.md` — **waived**: No published or tested platform is Windows since AC25 (owner decisions 2026-11-17 and 2026-11-18, 048's Resolved Question "Is Windows a supported platform?"), and the owner decided not to run a real Windows agent session; the CLI's staging-directory check itself is driven on the published platforms. The deferral lapsed with that session's task. (decided by the rule)
- convention: Permission Setup's closing rationale against a prompt on every bootstrap stands beside the Windows configured binary's per-run digest prompt — `framework/bootstrap/ductus.md` — **waived**: the agent's recommendation, adopted by the operator, 2026-11-21: that prompt over a trailing wildcard or no entry, and the same paragraph states it (decided by the rule)
- other: the pinned certutil -hashfile .ductus/bin/ductus.exe SHA256, a Git Bash relative path, is unmeasured on Windows, where the measurement harness passes a cygpath -w path — `framework/bootstrap/ductus.md` — **waived**: the procedure passed Git Bash paths to certutil before this change too, and no Windows runner exists since 048's AC25 (owner, 2026-11-19) (decided by the rule)
- bug: mid_wildcard does not flag a pattern whose first token is a wildcard, such as Bash(* ls) — `scripts/audit/permission-wildcard-position.sh` — **waived**: the predicate predates this change and serves both subjects, and no allow entry either set ships has that shape (decided by the rule)
- other: Family 29's seed parse is a third copy of the Agent Registry row read that Families 32c and 14 also carry — `scripts/audit/permission-wildcard-position.sh` — **waived**: each family is a standalone script by the audit contract and lib.sh holds bash helpers only, so a shared reader is a new surface rather than a mechanical fix; a broken parse reports findings, never a pass (decided by the rule)
- other — release-halves-publish-together's Context stated the pre-reorder workflow in the present tense (publish's old needs list, a release-then-publish ordering, the 2026-08-19 recovery status), a Behavior consequence compared against "today's", and its Behavior chain omitted cargo-audit and the push CI calls — `specs/048-govern-acquired-runtime/scenarios/release-halves-publish-together.md` — **fixed** (decided by the rule)
- other — fetch-archive-reads-its-proxy-once said each fetch applies the captured NO_PROXY alone, while `ProxyEnv::no_proxy` appends the loopback ranges (`LOOPBACK_NO_PROXY`) — `specs/048-govern-acquired-runtime/scenarios/fetch-archive-reads-its-proxy-once.md` — **fixed** (decided by the rule)
- convention — plan.md's Affected Files called `runtime/tests/fetch_archive_startup_env.rs` one test per named mutation; it holds one binary-level test, and the mutations' tests are library tests — `specs/048-govern-acquired-runtime/plan.md` — **fixed** (decided by the rule)
- convention — plan.md's pin decision narrated task 16's fetch of the `main` ref's `version` rather than stating the `{raw-ref}` fetch the bootstrap makes — `specs/048-govern-acquired-runtime/plan.md` — **fixed** (decided by the rule)
- convention — tasks.md task 28's handoff prose dates from 2026-10-30 and names tasks, a scratch file and a blocking count the tree no longer holds — `specs/048-govern-acquired-runtime/tasks.md` — **waived**: tasks.md is ephemeral, and task 28 is the closing task this review completes; no gate, criterion or later reader acts on its prose (decided by the rule)
- convention — the clarify reference's step 0 ran `.ductus/bin/ductus derive-dependencies` where the clarify command and the plan and implement references invoke the tool — `framework/reference/clarify.md` — **fixed** (decided by the rule)
- other — the State B notice lists no form for a run whose MCP file is not valid JSON, so its wiring was skipped; the Closing restart's skipped-wiring variant covers that run — `framework/bootstrap/ductus.md` — **waived**: the Closing restart's skipped-wiring variant in framework/bootstrap/ductus-procedure.md says the registration was skipped and names the file, and the State B notice rides that message, so what the operator reads is correct; a form in the notice list would only repeat it (decided by the rule)
- perf — Pointer materialization step 2 computes the two SHA-256 digests in two calls where one shasum or sha256sum call with both operands prints both — `framework/bootstrap/ductus.md` — **waived**: the two calls are what Permission Setup counts and what Windows' certutil, which takes one file, still needs; folding the other forms into one call changes the procedure's step and its stated counts, a procedure change rather than a mechanical fix (decided by the rule)
- perf — the release run repeated run-all.sh (its audit job and framework-checks step (h)) and cargo audit (its cargo-audit job and runtime.yml's audit job) before publish, and AC26's Resolved Question named no check it retires — `.github/workflows/runtime-release.yml` — **fixed**
- perf: `runtime-release.yml` compiles `cargo-zigbuild` and `cargo-cyclonedx` with `cargo install` on every tag run, while the called `runtime.yml`'s `audit` job takes `cargo-audit` prebuilt for the stated reason that a cargo install dominates wall-clock — `.github/workflows/runtime-release.yml` — **waived**: both jobs run only on a tag push and sit inside their timeout-minutes bounds (35 and 10); they are not a hot path, and the pins are exact (--version, hash-checked ziglang) (decided by the rule)

## Skipped passes

*None.*

## Excluded from scope

- `.claude/commands/ductus/amend.md`
- `.claude/commands/ductus/analyze.md`
- `.claude/commands/ductus/clarify.md`
- `.claude/commands/ductus/configure.md`
- `.claude/commands/ductus/consolidate.md`
- `.claude/commands/ductus/fold.md`
- `.claude/commands/ductus/groom.md`
- `.claude/commands/ductus/help.md`
- `.claude/commands/ductus/implement.md`
- `.claude/commands/ductus/link.md`
- `.claude/commands/ductus/log.md`
- `.claude/commands/ductus/plan.md`
- `.claude/commands/ductus/prune.md`
- `.claude/commands/ductus/review.md`
- `.claude/commands/ductus/specify.md`
- `.claude/commands/ductus/status.md`
- `.claude/commands/ductus/target.md`
- `.ductus/reference/analyze.md`
- `.ductus/reference/audit.md`
- `.ductus/reference/fold.md`
- `.ductus/reference/groom.md`
- `.ductus/reference/implement.md`
- `.ductus/reference/plan.md`
- `.ductus/reference/prune.md`
- `.ductus/reference/review.md`
- `.gitattributes`
- `.githooks/pre-commit`
- `.githooks/pre-push`
- `.github/workflows/runtime-currency.yml`
- `.pi/prompts/ductus-amend.md`
- `.pi/prompts/ductus-analyze.md`
- `.pi/prompts/ductus-clarify.md`
- `.pi/prompts/ductus-consolidate.md`
- `.pi/prompts/ductus-fold.md`
- `.pi/prompts/ductus-groom.md`
- `.pi/prompts/ductus-help.md`
- `.pi/prompts/ductus-implement.md`
- `.pi/prompts/ductus-link.md`
- `.pi/prompts/ductus-log.md`
- `.pi/prompts/ductus-plan.md`
- `.pi/prompts/ductus-prune.md`
- `.pi/prompts/ductus-review.md`
- `.pi/prompts/ductus-specify.md`
- `.pi/prompts/ductus-status.md`
- `.pi/prompts/ductus-target.md`
- `AGENTS.md`
- `README.md`
- `docs/analyze.md`
- `docs/cross-service-references.md`
- `docs/rules.md`
- `docs/runtime.md`
- `docs/slash-commands.md`
- `framework/bootstrap/configure/claude.md`
- `framework/bootstrap/ductus-procedure.md`
- `framework/bootstrap/hooks/ductus-pre-commit`
- `framework/bootstrap/hooks/ductus-pre-push`
- `framework/bootstrap/hooks/pre-push`
- `framework/commands/amend.md`
- `framework/commands/analyze.md`
- `framework/commands/clarify.md`
- `framework/commands/consolidate.md`
- `framework/commands/fold.md`
- `framework/commands/groom.md`
- `framework/commands/help.md`
- `framework/commands/implement.md`
- `framework/commands/link.md`
- `framework/commands/log.md`
- `framework/commands/plan.md`
- `framework/commands/prune.md`
- `framework/commands/review.md`
- `framework/commands/specify.md`
- `framework/commands/status.md`
- `framework/commands/target.md`
- `framework/migrations.toml`
- `framework/migrations/audit-record-relocate.md`
- `framework/migrations/criterion-label-backfill.md`
- `framework/migrations/ductus-rename.md`
- `framework/migrations/project-review-record.md`
- `framework/migrations/report-project-file-links-into-docs.md`
- `framework/migrations/section-digest-backfill.md`
- `framework/reference/analyze.md`
- `framework/reference/audit.md`
- `framework/reference/fold.md`
- `framework/reference/groom.md`
- `framework/reference/implement.md`
- `framework/reference/plan.md`
- `framework/reference/prune.md`
- `framework/reference/review.md`
- `framework/rules/accessibility-frontend.md`
- `framework/rules/observability-backend.md`
- `framework/rules/security-backend.md`
- `framework/rules/security-frontend.md`
- `framework/runtime-tools.txt`
- `framework/templates/ci/adopter-generators.yml`
- `framework/templates/spec/spec.md`
- `runtime/Cargo.toml`
- `runtime/README.md`
- `runtime/legacy-prose-commands.txt`
- `runtime/rust-toolchain.toml`
- `runtime/src/interpreter/analyze_tally.rs`
- `runtime/src/interpreter/mod.rs`
- `runtime/src/interpreter/payload.rs`
- `runtime/src/interpreter/stops.rs`
- `runtime/src/main.rs`
- `runtime/src/mcp/server.rs`
- `runtime/src/parser/mod.rs`
- `runtime/src/primitives/analyze_subjects.rs`
- `runtime/src/primitives/append_inbox.rs`
- `runtime/src/primitives/append_question.rs`
- `runtime/src/primitives/append_task.rs`
- `runtime/src/primitives/backfill_section_digest.rs`
- `runtime/src/primitives/bounded_lists.rs`
- `runtime/src/primitives/brief_re_read.rs`
- `runtime/src/primitives/check_artifact_size.rs`
- `runtime/src/primitives/check_artifacts.rs`
- `runtime/src/primitives/check_audit_records.rs`
- `runtime/src/primitives/check_corpus_links.rs`
- `runtime/src/primitives/check_departures.rs`
- `runtime/src/primitives/check_orphaned_references.rs`
- `runtime/src/primitives/check_owed_work.rs`
- `runtime/src/primitives/check_prescriptions.rs`
- `runtime/src/primitives/check_review_gate.rs`
- `runtime/src/primitives/check_rule_ids.rs`
- `runtime/src/primitives/check_step_references.rs`
- `runtime/src/primitives/check_stuck.rs`
- `runtime/src/primitives/check_unreviewed_code.rs`
- `runtime/src/primitives/commit_attribution.rs`
- `runtime/src/primitives/compute_review_scope.rs`
- `runtime/src/primitives/create_scenario.rs`
- `runtime/src/primitives/criterion_verdicts.rs`
- `runtime/src/primitives/dashboard.rs`
- `runtime/src/primitives/decisions.rs`
- `runtime/src/primitives/departures.rs`
- `runtime/src/primitives/derive_references.rs`
- `runtime/src/primitives/derive_routing_candidates.rs`
- `runtime/src/primitives/diff_cross_spec.rs`
- `runtime/src/primitives/discover_rule_files.rs`
- `runtime/src/primitives/fix_rounds.rs`
- `runtime/src/primitives/guarded.rs`
- `runtime/src/primitives/inbox_standing.rs`
- `runtime/src/primitives/invalidate_review.rs`
- `runtime/src/primitives/label_criteria.rs`
- `runtime/src/primitives/line_citations.rs`
- `runtime/src/primitives/lint_markdown.rs`
- `runtime/src/primitives/mark_criterion.rs`
- `runtime/src/primitives/mark_task.rs`
- `runtime/src/primitives/measure_reopenings.rs`
- `runtime/src/primitives/mechanical_sweep.rs`
- `runtime/src/primitives/merge_managed_block.rs`
- `runtime/src/primitives/merge_permissions.rs`
- `runtime/src/primitives/merge_status_hook.rs`
- `runtime/src/primitives/mod.rs`
- `runtime/src/primitives/owed_work.rs`
- `runtime/src/primitives/pipeline_view.rs`
- `runtime/src/primitives/process_decisions.rs`
- `runtime/src/primitives/process_waivers.rs`
- `runtime/src/primitives/project_parts.rs`
- `runtime/src/primitives/prune_plan.rs`
- `runtime/src/primitives/prune_project.rs`
- `runtime/src/primitives/prune_project/moves.rs`
- `runtime/src/primitives/prune_review.rs`
- `runtime/src/primitives/read_re_read.rs`
- `runtime/src/primitives/read_spec.rs`
- `runtime/src/primitives/read_tasks.rs`
- `runtime/src/primitives/register_service.rs`
- `runtime/src/primitives/relocate_audit_records.rs`
- `runtime/src/primitives/remove_inbox_item.rs`
- `runtime/src/primitives/resolve_anchor.rs`
- `runtime/src/primitives/resolve_constitutions.rs`
- `runtime/src/primitives/resolve_references.rs`
- `runtime/src/primitives/review_subject.rs`
- `runtime/src/primitives/rule_sections.rs`
- `runtime/src/primitives/rule_verdicts.rs`
- `runtime/src/primitives/set_status.rs`
- `runtime/src/primitives/shipped_rule_ids.txt`
- `runtime/src/primitives/spec_ownership.rs`
- `runtime/src/primitives/start_fix_rounds.rs`
- `runtime/src/primitives/write_analysis.rs`
- `runtime/src/primitives/write_review.rs`
- `runtime/src/primitives/write_review/departure_waivers.rs`
- `runtime/src/primitives/write_review/moved_scope.rs`
- `runtime/src/primitives/write_review/project_record.rs`
- `runtime/src/primitives/write_review/seed.rs`
- `runtime/src/schema/config_keys.rs`
- `runtime/src/schema/descriptions.rs`
- `runtime/src/schema/extensions.rs`
- `runtime/src/schema/paths.rs`
- `runtime/src/schema/primitives.rs`
- `runtime/src/schema/protocol.rs`
- `runtime/src/schema/registry.rs`
- `runtime/src/session.rs`
- `runtime/tests/check_artifact_size_cli.rs`
- `runtime/tests/check_audit_records_cli.rs`
- `runtime/tests/check_unreviewed_code_cli.rs`
- `runtime/tests/common/mod.rs`
- `runtime/tests/crlf_preservation.rs`
- `runtime/tests/cross_service.rs`
- `runtime/tests/derive_references_golden.rs`
- `runtime/tests/exec_subprocess.rs`
- `runtime/tests/fix_rounds.rs`
- `runtime/tests/fixtures/cross-service-basic/checkouts/api/specs/003-user/scenarios/edge.md`
- `runtime/tests/fixtures/cross-service-basic/specs/002-targets/spec.md`
- `runtime/tests/fixtures/implement-basic/.govern.session.toml`
- `runtime/tests/fixtures/implement-basic/stdin.jsonl`
- `runtime/tests/fixtures/plan-basic/.govern.session.toml`
- `runtime/tests/fixtures/review-basic/specs/007-review/plan.md`
- `runtime/tests/fixtures/review-basic/specs/007-review/spec.md`
- `runtime/tests/fixtures/specify-basic/.govern.session.toml`
- `runtime/tests/golden/cross-service-targets.jsonl`
- `runtime/tests/golden/derive-generators/refs-branch-refs.md`
- `runtime/tests/golden/derive-generators/refs-directory-link.md`
- `runtime/tests/golden/derive-generators/refs-mistyped-file.md`
- `runtime/tests/golden/derive-generators/refs-no-feature-dir.md`
- `runtime/tests/golden/derive-generators/refs-scenario-link.md`
- `runtime/tests/golden/derive-generators/refs-unreachable-anchored-only.md`
- `runtime/tests/golden/derive-generators/refs-wrong-root-harvested.md`
- `runtime/tests/golden/implement-basic.jsonl`
- `runtime/tests/golden/plan-basic.jsonl`
- `runtime/tests/golden/review-basic.jsonl`
- `runtime/tests/golden/specify-basic.jsonl`
- `runtime/tests/mcp.rs`
- `runtime/tests/measure_reopenings.rs`
- `runtime/tests/mechanical_sweep_parity.rs`
- `runtime/tests/merge_status_hook.rs`
- `runtime/tests/parity.rs`
- `runtime/tests/result_sizes.rs`
- `runtime/tests/review_command.rs`
- `runtime/tests/size_hook.rs`
- `runtime/tests/walker.rs`
- `scripts/analyze/analyze_lib.py`
- `scripts/analyze/briefs.py`
- `scripts/analyze/check.py`
- `scripts/analyze/combine.py`
- `scripts/analyze/detect.py`
- `scripts/analyze/record.py`
- `scripts/analyze/scenario-brief.md`
- `scripts/analyze/split.py`
- `scripts/analyze/step15-brief.md`
- `scripts/audit/adopter-shell-behavior.sh`
- `scripts/audit/archive-contents.sh`
- `scripts/audit/cross-doc-consistency.sh`
- `scripts/audit/done-spec-criteria.sh`
- `scripts/audit/promotion-coverage.sh`
- `scripts/audit/rename-sweep-residue.sh`
- `scripts/audit/run-all.sh`
- `scripts/audit/shipped-anchor-resolution.sh`
- `scripts/audit/ssot-invariants.sh`
- `scripts/audit/sweep-target-manifest-parity.sh`
- `scripts/audit/transitional-bootstrap-parity.sh`
- `scripts/check-release-tag.sh`
- `scripts/check-runtime-currency.sh`
- `scripts/install-hooks.sh`
- `scripts/lint-governing-size.sh`
- `scripts/lint-tool-coverage.sh`
- `scripts/mutation/artifact-size-bounded.py`
- `scripts/mutation/audit-records-085.py`
- `scripts/mutation/clarify-scenario-questions-046.py`
- `scripts/mutation/commit-counts.py`
- `scripts/mutation/compare-and-set-041.py`
- `scripts/mutation/compare-and-set-066.py`
- `scripts/mutation/create-scenario-exclusive.py`
- `scripts/mutation/criteria-in-review-066.py`
- `scripts/mutation/criterion-sweep-066.py`
- `scripts/mutation/cross-service-references.py`
- `scripts/mutation/departure-waivers.py`
- `scripts/mutation/departures.py`
- `scripts/mutation/exec-arguments.py`
- `scripts/mutation/exec-clarify-branches-022.py`
- `scripts/mutation/exec-command-bindings-022.py`
- `scripts/mutation/exec-implement-stops-022.py`
- `scripts/mutation/first-review-scope-086.py`
- `scripts/mutation/freshness-results-have-a-bounded-size.py`
- `scripts/mutation/gate-body-questions-066.py`
- `scripts/mutation/line-citation-strip-066.py`
- `scripts/mutation/loop-inputs-screened.py`
- `scripts/mutation/moved-scope-066.py`
- `scripts/mutation/never-owed-084.py`
- `scripts/mutation/outcomes-outside-the-scope-086.py`
- `scripts/mutation/owed-at-084.py`
- `scripts/mutation/owed-work-084.py`
- `scripts/mutation/owner-reviews-067.py`
- `scripts/mutation/plan-edit-takes-no-back-edge.py`
- `scripts/mutation/process-decisions-results-bounded.py`
- `scripts/mutation/process-decisions-retained.py`
- `scripts/mutation/project-parts-087.py`
- `scripts/mutation/project-record-084.py`
- `scripts/mutation/prune-project-containment.py`
- `scripts/mutation/prune-project.py`
- `scripts/mutation/prune-review-086.py`
- `scripts/mutation/register-service-extension-022.py`
- `scripts/mutation/reopen-measure.py`
- `scripts/mutation/resolve-constitutions-size.py`
- `scripts/mutation/review-022-fixes-2026-11-19.py`
- `scripts/mutation/review-022-since-1a71b69f.py`
- `scripts/mutation/review-022-since-24497bf7.py`
- `scripts/mutation/review-022-task-41.py`
- `scripts/mutation/review-022-task-42.py`
- `scripts/mutation/review-022-task-46.py`
- `scripts/mutation/review-departures-bounded.py`
- `scripts/mutation/review-drops-unowned-086.py`
- `scripts/mutation/review-read-credit.py`
- `scripts/mutation/review-scope-cells-and-deletions.py`
- `scripts/mutation/reviews-follow-what-changed.py`
- `scripts/mutation/routing-path-claims.py`
- `scripts/mutation/rule-judgments-088.py`
- `scripts/mutation/rule-verdicts-converge.py`
- `scripts/mutation/run.py`
- `scripts/mutation/scope-attribution.py`
- `scripts/mutation/scope-results-bounded.py`
- `scripts/mutation/site-anchors-020.py`
- `scripts/mutation/spec-ownership-086.py`
- `scripts/mutation/status-count-084.py`
- `scripts/mutation/stderr-warnings-022.py`
- `scripts/mutation/suffixed-task-number.py`
- `scripts/mutation/unreadable-scenario-paths-046.py`
- `scripts/mutation/unreviewed-code-084.py`
- `scripts/mutation/waiver-notices-flatten.py`
- `scripts/mutation/waivers-bounded.py`
- `scripts/stale-literals.sh`
- `scripts/tests/test-analyze-scripts.py`
- `scripts/tests/test-archive-contents.sh`
- `scripts/tests/test-audit-path-containment.sh`
- `scripts/tests/test-audit-record-gate.sh`
- `scripts/tests/test-check-release-tag.sh`
- `scripts/tests/test-check-runtime-currency.sh`
- `scripts/tests/test-done-spec-owed-work.sh`
- `scripts/tests/test-lint-governing-size.sh`
- `scripts/tests/test-pre-commit-staging.sh`
- `scripts/tests/test-run-workflow-steps.sh`
- `scripts/tests/test-stale-literals.sh`
- `specs/000-slash-commands/plan.md`
- `specs/000-slash-commands/review.md`
- `specs/000-slash-commands/scenarios/a-done-stop-says-the-request-is-not-built.md`
- `specs/000-slash-commands/scenarios/command-autocomplete-summary.md`
- `specs/000-slash-commands/scenarios/criterion-route-after-draft.md`
- `specs/000-slash-commands/scenarios/implement-stops-below-planned.md`
- `specs/000-slash-commands/scenarios/scenario-without-task-visibility.md`
- `specs/000-slash-commands/scenarios/target-clear-flag.md`
- `specs/000-slash-commands/spec.md`
- `specs/002-project-scaffolding/analysis.md`
- `specs/002-project-scaffolding/plan.md`
- `specs/002-project-scaffolding/spec.md`
- `specs/003-bootstrap-automation/analysis.md`
- `specs/003-bootstrap-automation/plan.md`
- `specs/003-bootstrap-automation/review.md`
- `specs/003-bootstrap-automation/spec.md`
- `specs/003-bootstrap-automation/tasks.md`
- `specs/006-bug-workflow/spec.md`
- `specs/007-govern-workflow/plan.md`
- `specs/007-govern-workflow/spec.md`
- `specs/007-govern-workflow/tasks.md`
- `specs/008-security-rules/analysis.md`
- `specs/008-security-rules/plan.md`
- `specs/008-security-rules/review.md`
- `specs/008-security-rules/scenarios/a-cache-partition-is-purged-when-the-session-ends.md`
- `specs/008-security-rules/scenarios/a-statement-carries-one-obligation-keyword.md`
- `specs/008-security-rules/scenarios/a-throwaway-credential-owes-no-revocation-path.md`
- `specs/008-security-rules/scenarios/an-absent-origin-on-a-cookie-connection-is-flagged.md`
- `specs/008-security-rules/scenarios/be-deps-005-flags-what-its-statement-requires.md`
- `specs/008-security-rules/scenarios/rules-are-as-short-as-their-required-content.md`
- `specs/008-security-rules/scenarios/security-rules-flag-what-their-sources-support.md`
- `specs/008-security-rules/scenarios/the-tag-check-reads-every-entry-above-the-newest-version.md`
- `specs/008-security-rules/spec.md`
- `specs/008-security-rules/tasks.md`
- `specs/009-scenario-targeting/analysis.md`
- `specs/009-scenario-targeting/plan.md`
- `specs/009-scenario-targeting/review.md`
- `specs/009-scenario-targeting/spec.md`
- `specs/010-agent-autonomy/plan.md`
- `specs/010-agent-autonomy/spec.md`
- `specs/011-brownfield-process/spec.md`
- `specs/012-multi-agent-govern/review.md`
- `specs/012-multi-agent-govern/scenarios/settings-template-bash-allowlist.md`
- `specs/012-multi-agent-govern/spec.md`
- `specs/012-multi-agent-govern/tasks.md`
- `specs/013-text-first-artifacts/plan.md`
- `specs/013-text-first-artifacts/scenarios/criterion-identifiers.md`
- `specs/013-text-first-artifacts/spec.md`
- `specs/014-reclarify-backedge/analysis.md`
- `specs/014-reclarify-backedge/plan.md`
- `specs/014-reclarify-backedge/review.md`
- `specs/014-reclarify-backedge/scenarios/reopen-after-informal-edits.md`
- `specs/014-reclarify-backedge/spec.md`
- `specs/015-tarball-fetch/analysis.md`
- `specs/015-tarball-fetch/plan.md`
- `specs/015-tarball-fetch/review.md`
- `specs/015-tarball-fetch/spec.md`
- `specs/015-tarball-fetch/tasks.md`
- `specs/016-cross-cutting-rules/plan.md`
- `specs/016-cross-cutting-rules/review.md`
- `specs/016-cross-cutting-rules/spec.md`
- `specs/017-derive-dont-ask/analysis.md`
- `specs/017-derive-dont-ask/data-model.md`
- `specs/017-derive-dont-ask/plan.md`
- `specs/017-derive-dont-ask/review.md`
- `specs/017-derive-dont-ask/scenarios/a-path-list-commit-leaves-the-shared-index-current.md`
- `specs/017-derive-dont-ask/scenarios/tracked-specs-not-worktree.md`
- `specs/017-derive-dont-ask/spec.md`
- `specs/017-derive-dont-ask/tasks.md`
- `specs/018-adopter-owned-pre-commit/plan.md`
- `specs/018-adopter-owned-pre-commit/review.md`
- `specs/018-adopter-owned-pre-commit/spec.md`
- `specs/019-config-decisions/analysis.md`
- `specs/019-config-decisions/review.md`
- `specs/019-config-decisions/spec.md`
- `specs/020-code-review/analysis.md`
- `specs/020-code-review/data-model.md`
- `specs/020-code-review/plan.md`
- `specs/020-code-review/review.md`
- `specs/020-code-review/scenarios/every-loaded-rule-file-has-a-pass.md`
- `specs/020-code-review/scenarios/waiver-expiry.md`
- `specs/020-code-review/scenarios/waiver-file-lists.md`
- `specs/020-code-review/spec.md`
- `specs/020-code-review/tasks.md`
- `specs/021-runtime-boundary/plan.md`
- `specs/021-runtime-boundary/review.md`
- `specs/021-runtime-boundary/spec.md`
- `specs/022-deterministic-runtime/analysis.md`
- `specs/022-deterministic-runtime/data-model.md`
- `specs/022-deterministic-runtime/plan.md`
- `specs/022-deterministic-runtime/review.md`
- `specs/022-deterministic-runtime/scenarios/a-confirmed-gate-authorizes-the-writes-after-it.md`
- `specs/022-deterministic-runtime/scenarios/append-primitive-marker-normalization.md`
- `specs/022-deterministic-runtime/scenarios/ask-consolidation.md`
- `specs/022-deterministic-runtime/scenarios/commands-dir-parameterization.md`
- `specs/022-deterministic-runtime/scenarios/coverage-expansion-primitives.md`
- `specs/022-deterministic-runtime/scenarios/coverage-residue-cleanup.md`
- `specs/022-deterministic-runtime/scenarios/exec-clarify-asks-each-open-question.md`
- `specs/022-deterministic-runtime/scenarios/govern-bootstrap.md`
- `specs/022-deterministic-runtime/scenarios/groom-command-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/implement-completion-gate.md`
- `specs/022-deterministic-runtime/scenarios/link-registration-is-an-extension-point.md`
- `specs/022-deterministic-runtime/scenarios/parser-nested-list-continuation.md`
- `specs/022-deterministic-runtime/scenarios/parser-walker-conventions.md`
- `specs/022-deterministic-runtime/scenarios/resolve-references-cli-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-exec-wiring.md`
- `specs/022-deterministic-runtime/scenarios/review-runtime-acceleration.md`
- `specs/022-deterministic-runtime/scenarios/review-scope-parse-fidelity.md`
- `specs/022-deterministic-runtime/scenarios/routing-ranks-by-claimed-path.md`
- `specs/022-deterministic-runtime/scenarios/runtime-review-019-hardening.md`
- `specs/022-deterministic-runtime/scenarios/scaffolding-primitives.md`
- `specs/022-deterministic-runtime/scenarios/scenario-open-question-signal.md`
- `specs/022-deterministic-runtime/scenarios/spec-side-parser-hardening.md`
- `specs/022-deterministic-runtime/scenarios/specify-routes-before-scaffolding.md`
- `specs/022-deterministic-runtime/scenarios/the-pi-command-candidate.md`
- `specs/022-deterministic-runtime/scenarios/write-boundary-path-normalization.md`
- `specs/022-deterministic-runtime/scenarios/write-session-primitive.md`
- `specs/022-deterministic-runtime/spec.md`
- `specs/022-deterministic-runtime/tasks.md`
- `specs/023-govern-refinement/plan.md`
- `specs/023-govern-refinement/review.md`
- `specs/023-govern-refinement/scenarios/configure-inert-write-path-entries.md`
- `specs/023-govern-refinement/scenarios/configure-permission-pattern-safety.md`
- `specs/023-govern-refinement/scenarios/configure-retires-formerly-canonical-entries.md`
- `specs/023-govern-refinement/scenarios/living-specs.md`
- `specs/023-govern-refinement/spec.md`
- `specs/023-govern-refinement/tasks.md`
- `specs/024-rule-loader/plan.md`
- `specs/024-rule-loader/review.md`
- `specs/024-rule-loader/spec.md`
- `specs/025-rule-opt-out/review.md`
- `specs/025-rule-opt-out/scenarios/a-malformed-disabled-entry-fails-fast.md`
- `specs/025-rule-opt-out/spec.md`
- `specs/026-framework-self-audit/analysis.md`
- `specs/026-framework-self-audit/plan.md`
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md`
- `specs/026-framework-self-audit/scenarios/family-18-marker-list-parity.md`
- `specs/026-framework-self-audit/scenarios/family-23-sweep-target-manifest-parity.md`
- `specs/026-framework-self-audit/scenarios/family-27-done-spec-unchecked-criteria.md`
- `specs/026-framework-self-audit/scenarios/family-28-audit-family-registry-parity.md`
- `specs/026-framework-self-audit/scenarios/family-34-step-reference-integrity.md`
- `specs/026-framework-self-audit/scenarios/family-39-shipped-anchor-resolution.md`
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md`
- `specs/026-framework-self-audit/spec.md`
- `specs/026-framework-self-audit/tasks.md`
- `specs/027-bootstrap-migration-registry/analysis.md`
- `specs/027-bootstrap-migration-registry/plan.md`
- `specs/027-bootstrap-migration-registry/review.md`
- `specs/027-bootstrap-migration-registry/scenarios/migration-chain-reference-integrity.md`
- `specs/027-bootstrap-migration-registry/spec.md`
- `specs/027-bootstrap-migration-registry/tasks.md`
- `specs/029-bootstrap-runtime-autowire/plan.md`
- `specs/029-bootstrap-runtime-autowire/review.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/archive-fetch-direct-codeload.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/project-inputs-asked-once.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/runtime-probe-parity-audit.md`
- `specs/029-bootstrap-runtime-autowire/scenarios/state-a-deterministic-path-forcing.md`
- `specs/029-bootstrap-runtime-autowire/spec.md`
- `specs/029-bootstrap-runtime-autowire/tasks.md`
- `specs/030-cross-service-references/analysis.md`
- `specs/030-cross-service-references/data-model.md`
- `specs/030-cross-service-references/plan.md`
- `specs/030-cross-service-references/review.md`
- `specs/030-cross-service-references/scenarios/malformed-and-scenario-links-are-reported.md`
- `specs/030-cross-service-references/scenarios/referenced-service-spec-root.md`
- `specs/030-cross-service-references/scenarios/registration-writes-through-a-primitive.md`
- `specs/030-cross-service-references/scenarios/unreachable-services-keep-their-entries.md`
- `specs/030-cross-service-references/spec.md`
- `specs/030-cross-service-references/tasks.md`
- `specs/033-rule-surface-setting/review.md`
- `specs/034-performance-backend-rules/review.md`
- `specs/034-performance-backend-rules/spec.md`
- `specs/035-groom-session-target/plan.md`
- `specs/035-groom-session-target/review.md`
- `specs/035-groom-session-target/scenarios/confirmation-names-reopen.md`
- `specs/035-groom-session-target/scenarios/reopen-done-spec-on-scenario.md`
- `specs/036-quality-cross-rules/analysis.md`
- `specs/036-quality-cross-rules/review.md`
- `specs/037-observability-backend-rules/analysis.md`
- `specs/037-observability-backend-rules/plan.md`
- `specs/037-observability-backend-rules/review.md`
- `specs/037-observability-backend-rules/spec.md`
- `specs/037-observability-backend-rules/tasks.md`
- `specs/038-concurrency-backend-rules/review.md`
- `specs/038-concurrency-backend-rules/spec.md`
- `specs/038-concurrency-backend-rules/tasks.md`
- `specs/039-reliability-backend-rules/plan.md`
- `specs/039-reliability-backend-rules/review.md`
- `specs/039-reliability-backend-rules/spec.md`
- `specs/039-reliability-backend-rules/tasks.md`
- `specs/040-configurable-specs-dir/plan.md`
- `specs/040-configurable-specs-dir/scenarios/command-prose-resolves-spec-root.md`
- `specs/040-configurable-specs-dir/spec.md`
- `specs/041-task-pruning/data-model.md`
- `specs/041-task-pruning/plan.md`
- `specs/041-task-pruning/review.md`
- `specs/041-task-pruning/scenarios/a-plan-edit-does-not-reopen-a-done-spec.md`
- `specs/041-task-pruning/scenarios/a-suffixed-task-number-is-a-task.md`
- `specs/041-task-pruning/scenarios/prune-all-walks-every-spec.md`
- `specs/041-task-pruning/scenarios/prune-reduces-the-spec-directory.md`
- `specs/041-task-pruning/scenarios/prune-walks-the-project-files.md`
- `specs/041-task-pruning/spec.md`
- `specs/041-task-pruning/tasks.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/analysis.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/plan.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/review.md`
- `specs/042-consolidate-govern-per-project-files-under-govern-directory/spec.md`
- `specs/043-workflows-sunset/review.md`
- `specs/043-workflows-sunset/spec.md`
- `specs/044-relocate-constitution-under-govern-directory/plan.md`
- `specs/045-decision-state-drift-detection/data-model.md`
- `specs/045-decision-state-drift-detection/plan.md`
- `specs/045-decision-state-drift-detection/review.md`
- `specs/045-decision-state-drift-detection/spec.md`
- `specs/046-scenario-open-question-visibility/analysis.md`
- `specs/046-scenario-open-question-visibility/plan.md`
- `specs/046-scenario-open-question-visibility/review.md`
- `specs/046-scenario-open-question-visibility/spec.md`
- `specs/046-scenario-open-question-visibility/tasks.md`
- `specs/047-analyze-findings-durability/plan.md`
- `specs/047-analyze-findings-durability/review.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-record-freshness.md`
- `specs/047-analyze-findings-durability/scenarios/analyze-run-durability.md`
- `specs/047-analyze-findings-durability/spec.md`
- `specs/049-rename-govern-to-ductus/plan.md`
- `specs/049-rename-govern-to-ductus/review.md`
- `specs/049-rename-govern-to-ductus/spec.md`
- `specs/049-rename-govern-to-ductus/tasks.md`
- `specs/050-constitution/analysis.md`
- `specs/050-constitution/plan.md`
- `specs/050-constitution/review.md`
- `specs/050-constitution/scenarios/a-canonical-source-is-pointed-at-not-copied.md`
- `specs/050-constitution/scenarios/a-decision-is-attributed-to-whoever-made-it.md`
- `specs/050-constitution/scenarios/a-declared-cross-spec-impact-gates-done.md`
- `specs/050-constitution/scenarios/a-primitive-is-probed-in-a-local-clone.md`
- `specs/050-constitution/scenarios/a-retired-filename-leaves-a-decision-record.md`
- `specs/050-constitution/scenarios/adopter-practices-classified-for-promotion.md`
- `specs/050-constitution/scenarios/findings-route-by-scope.md`
- `specs/050-constitution/scenarios/knowledge-routes-by-population-not-by-kind.md`
- `specs/050-constitution/spec.md`
- `specs/050-constitution/tasks.md`
- `specs/051-branch-scoped-spec-numbering/plan.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-fold-owed-to-another-tree-does-not-hold-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/a-pending-fold-never-holds-done.md`
- `specs/051-branch-scoped-spec-numbering/scenarios/fold-target-checked-before-the-rewrite.md`
- `specs/051-branch-scoped-spec-numbering/spec.md`
- `specs/051-branch-scoped-spec-numbering/tasks.md`
- `specs/052-spec-supersession-and-consolidation/analysis.md`
- `specs/052-spec-supersession-and-consolidation/review.md`
- `specs/052-spec-supersession-and-consolidation/scenarios/stranded-session-after-removal.md`
- `specs/052-spec-supersession-and-consolidation/tasks.md`
- `specs/054-remove-supersession/plan.md`
- `specs/054-remove-supersession/review.md`
- `specs/054-remove-supersession/spec.md`
- `specs/055-shared-constitution/data-model.md`
- `specs/055-shared-constitution/plan.md`
- `specs/055-shared-constitution/review.md`
- `specs/055-shared-constitution/spec.md`
- `specs/055-shared-constitution/tasks.md`
- `specs/056-bootstrap-archive-boundary-split/analysis.md`
- `specs/056-bootstrap-archive-boundary-split/plan.md`
- `specs/056-bootstrap-archive-boundary-split/review.md`
- `specs/056-bootstrap-archive-boundary-split/spec.md`
- `specs/056-bootstrap-archive-boundary-split/tasks.md`
- `specs/057-analyze-artifact-and-record-relocation/data-model.md`
- `specs/057-analyze-artifact-and-record-relocation/spec.md`
- `specs/057-analyze-artifact-and-record-relocation/tasks.md`
- `specs/058-findings-route-at-discovery/analysis.md`
- `specs/058-findings-route-at-discovery/data-model.md`
- `specs/058-findings-route-at-discovery/plan.md`
- `specs/058-findings-route-at-discovery/review.md`
- `specs/058-findings-route-at-discovery/scenarios/findings-cost-in-proportion-to-risk.md`
- `specs/058-findings-route-at-discovery/spec.md`
- `specs/059-project-in-a-repository-subdirectory/plan.md`
- `specs/059-project-in-a-repository-subdirectory/review.md`
- `specs/059-project-in-a-repository-subdirectory/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/analysis.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/plan.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/review.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/scenarios/rule-judging-runs-from-repo-scripts.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/spec.md`
- `specs/060-exec-analyze-assesses-each-loaded-rule/tasks.md`
- `specs/061-updates-track-the-latest-release-tag/analysis.md`
- `specs/061-updates-track-the-latest-release-tag/plan.md`
- `specs/061-updates-track-the-latest-release-tag/review.md`
- `specs/061-updates-track-the-latest-release-tag/spec.md`
- `specs/062-concurrent-session-targets/plan.md`
- `specs/062-concurrent-session-targets/review.md`
- `specs/062-concurrent-session-targets/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/analysis.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/data-model.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/plan.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/a-plan-trim-does-not-reopen-a-done-spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/an-invalid-threshold-fails-fast.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/scenarios/project-files-are-measured.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/spec.md`
- `specs/063-oversized-artifacts-warn-with-a-fix/tasks.md`
- `specs/064-pi-host-support/analysis.md`
- `specs/064-pi-host-support/plan.md`
- `specs/064-pi-host-support/scenarios/the-bridge-closes-its-server-at-shutdown.md`
- `specs/064-pi-host-support/spec.md`
- `specs/064-pi-host-support/tasks.md`
- `specs/065-configurable-source-repository/plan.md`
- `specs/065-configurable-source-repository/spec.md`
- `specs/066-audit-records-and-the-completion-gate/analysis.md`
- `specs/066-audit-records-and-the-completion-gate/data-model.md`
- `specs/066-audit-records-and-the-completion-gate/plan.md`
- `specs/066-audit-records-and-the-completion-gate/review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-commit-after-the-scope-was-resolved-refuses-the-write.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-multi-number-renumber-is-one-rewrite.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-renamed-file-contributes-its-rewrites.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-review-states-what-it-read.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-supplied-summary-carries-the-loops-account.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/a-write-result-states-what-it-wrote.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/an-empty-scope-flag-does-not-decide-the-denominator.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/criteria-are-verified-in-review.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/freshness-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/process-waivers-file-lists.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-base-includes-the-transition-commit.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-includes-uncommitted-work.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-scope-plan-affected-table-format.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/review-staleness-on-done-specs.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/scope-results-have-a-bounded-size.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-committed-tree-horizon.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/the-cross-spec-impact-gate.md`
- `specs/066-audit-records-and-the-completion-gate/scenarios/write-analysis-and-the-second-gate.md`
- `specs/066-audit-records-and-the-completion-gate/spec.md`
- `specs/066-audit-records-and-the-completion-gate/tasks.md`
- `specs/067-analyze-and-audit-checks/analysis.md`
- `specs/067-analyze-and-audit-checks/data-model.md`
- `specs/067-analyze-and-audit-checks/plan.md`
- `specs/067-analyze-and-audit-checks/review.md`
- `specs/067-analyze-and-audit-checks/scenarios/a-none-list-item-is-no-open-question.md`
- `specs/067-analyze-and-audit-checks/scenarios/adopter-generator-promotion.md`
- `specs/067-analyze-and-audit-checks/scenarios/anchor-reference-kinds.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-references-unstaged-drift-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/derive-unparseable-frontmatter-is-reported.md`
- `specs/067-analyze-and-audit-checks/scenarios/disposition-drift-is-advisory.md`
- `specs/067-analyze-and-audit-checks/scenarios/orphaned-reference-check.md`
- `specs/067-analyze-and-audit-checks/scenarios/traverse-deps-cycle-check.md`
- `specs/067-analyze-and-audit-checks/spec.md`
- `specs/067-analyze-and-audit-checks/tasks.md`
- `specs/068-api-backend-rules/review.md`
- `specs/068-api-backend-rules/spec.md`
- `specs/068-api-backend-rules/tasks.md`
- `specs/069-accessibility-frontend-rules/plan.md`
- `specs/069-accessibility-frontend-rules/review.md`
- `specs/069-accessibility-frontend-rules/spec.md`
- `specs/069-accessibility-frontend-rules/tasks.md`
- `specs/070-performance-frontend-rules/review.md`
- `specs/070-performance-frontend-rules/spec.md`
- `specs/071-command-reference-split/plan.md`
- `specs/071-command-reference-split/review.md`
- `specs/071-command-reference-split/spec.md`
- `specs/071-command-reference-split/tasks.md`
- `specs/072-governing-documents-stay-within-one-read/plan.md`
- `specs/072-governing-documents-stay-within-one-read/spec.md`
- `specs/073-decided-rule-departures-are-recorded/analysis.md`
- `specs/073-decided-rule-departures-are-recorded/data-model.md`
- `specs/073-decided-rule-departures-are-recorded/plan.md`
- `specs/073-decided-rule-departures-are-recorded/review.md`
- `specs/073-decided-rule-departures-are-recorded/spec.md`
- `specs/073-decided-rule-departures-are-recorded/tasks.md`
- `specs/075-agents-md-holds-what-every-session-needs/analysis.md`
- `specs/075-agents-md-holds-what-every-session-needs/plan.md`
- `specs/075-agents-md-holds-what-every-session-needs/review.md`
- `specs/075-agents-md-holds-what-every-session-needs/spec.md`
- `specs/075-agents-md-holds-what-every-session-needs/tasks.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/analysis.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/data-model.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/plan.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/review.md`
- `specs/076-waived-and-deferred-findings-are-distinct-dispositions/spec.md`
- `specs/077-security-cross-rules/analysis.md`
- `specs/077-security-cross-rules/data-model.md`
- `specs/077-security-cross-rules/plan.md`
- `specs/077-security-cross-rules/review.md`
- `specs/077-security-cross-rules/scenarios/url-pii-query-only-and-oauth-stricter-than-rfc-9700.md`
- `specs/077-security-cross-rules/spec.md`
- `specs/077-security-cross-rules/tasks.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/analysis.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/data-model.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/plan.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/review.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/spec.md`
- `specs/078-review-fix-rounds-are-re-read-within-a-bound/tasks.md`
- `specs/079-review-and-analysis-work-converges/analysis.md`
- `specs/079-review-and-analysis-work-converges/data-model.md`
- `specs/079-review-and-analysis-work-converges/plan.md`
- `specs/079-review-and-analysis-work-converges/research.md`
- `specs/079-review-and-analysis-work-converges/review.md`
- `specs/079-review-and-analysis-work-converges/spec.md`
- `specs/079-review-and-analysis-work-converges/tasks.md`
- `specs/080-deterministic-runtime-efficiency/analysis.md`
- `specs/080-deterministic-runtime-efficiency/data-model.md`
- `specs/080-deterministic-runtime-efficiency/plan.md`
- `specs/080-deterministic-runtime-efficiency/research.md`
- `specs/080-deterministic-runtime-efficiency/review.md`
- `specs/080-deterministic-runtime-efficiency/scenarios/groom-derives-routing-candidates.md`
- `specs/080-deterministic-runtime-efficiency/spec.md`
- `specs/080-deterministic-runtime-efficiency/tasks.md`
- `specs/081-reviews-and-checks-follow-what-changed/plan.md`
- `specs/081-reviews-and-checks-follow-what-changed/review.md`
- `specs/081-reviews-and-checks-follow-what-changed/spec.md`
- `specs/082-rule-assessments-converge-across-runs/data-model.md`
- `specs/082-rule-assessments-converge-across-runs/plan.md`
- `specs/082-rule-assessments-converge-across-runs/spec.md`
- `specs/082-rule-assessments-converge-across-runs/tasks.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/analysis.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/plan.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/review.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/spec.md`
- `specs/083-commits-are-attributed-to-specs-without-a-subject-convention/tasks.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/analysis.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/data-model.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/plan.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/review.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/review-owed-on-a-done-spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/scenarios/uncommitted-paths-in-another-specs-directory.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/spec.md`
- `specs/084-reopen-for-owed-code-review-every-code-change/tasks.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/analysis.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/data-model.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/plan.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/review.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/spec.md`
- `specs/085-the-audit-record-gate-reads-records-through-the-runtime/tasks.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/analysis.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/plan.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/review.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/spec.md`
- `specs/086-review-records-hold-only-what-their-scope-judged/tasks.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/analysis.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/plan.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/review.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/spec.md`
- `specs/087-parts-moved-out-of-a-project-file-are-read-measured-and-pruned-as-that-file/tasks.md`
- `specs/088-rule-judgments-cost-only-what-changed/analysis.md`
- `specs/088-rule-judgments-cost-only-what-changed/data-model.md`
- `specs/088-rule-judgments-cost-only-what-changed/plan.md`
- `specs/088-rule-judgments-cost-only-what-changed/review.md`
- `specs/088-rule-judgments-cost-only-what-changed/spec.md`
- `specs/088-rule-judgments-cost-only-what-changed/tasks.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/analysis.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/plan.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/review.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/spec.md`
- `specs/089-the-pipeline-s-own-cost-is-stated-and-bounded/tasks.md`
- `specs/README.md`
- `specs/inbox.md`
- `specs/review.md`
- `specs/022-deterministic-runtime/plan.md` — left out of fix round 1
- `specs/026-framework-self-audit/plan.md` — left out of fix round 1
- `specs/026-framework-self-audit/scenarios/audit-ci-hard-gate.md` — left out of fix round 1
- `specs/026-framework-self-audit/scenarios/family-40-deprecated-rules-are-removed-on-time.md` — left out of fix round 1
- `specs/026-framework-self-audit/spec.md` — left out of fix round 1

## Unexamined governance

*None.*

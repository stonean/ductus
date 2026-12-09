---
title: "015-tarball-fetch — plan"
---

# 015 — Tarball Fetch Plan

Implements [015 — Tarball Fetch](spec.md).

## Overview

The installer change is localized to one source file: `framework/bootstrap/ductus.md`. Three sections need edits — the **Agent Registry** table (the Claude `settings_template` value), the **File Fetching** section (replaced wholesale), and the **Post-Write Integrity Check** plus one **Edge Cases** bullet (wording reconciled with the new transport). No template, scaffolding-manifest or `configure.md` changes. The archive trim (AC14) adds the `.gitattributes` export-ignore lines and audit Family 42 with its fixture test, as **The archive carries only what a run reads** and **Affected Files** say.

The generator (`scripts/gen-claude-commands.sh`) does not regenerate `ductus.md`, a hand-maintained `framework/` source (`AGENTS.md`, Project Structure: "everything that ships to adopted projects via `/ductus`"). Edits land directly in the source.

## Technical Decisions

### Fetch and extract sequencing

`mktemp -d -t ductus-XXXXXX` lands under `$TMPDIR` on macOS and `/tmp` on Linux without hardcoding either. The archive is fetched into `{tempdir}/framework.tar.gz` and extracted with `tar -xzf` into `{tempdir}` (`framework/bootstrap/ductus.md`, Archive fetch and extract). Failure is detected by each command's exit status, then by the extraction producing exactly one top-level directory, the framework root, whose name GitHub derives from the ref. Any failure of the three (curl, tar, no single root) triggers the same abort message the spec mandates.

**Bounds and transport** (`BE-TIMEOUT-001`, `BE-DATA-001`, `BE-DATA-011`). In a State-A or State-B run the `fetch-archive` primitive makes this request, and the `curl` in `framework/bootstrap/ductus.md`'s Archive fetch and extract section specifies what it does. 022's plan, under its `fetch-archive` transport heading, holds the commitments: `FETCH_TIMEOUT` bounds any one stall and `FETCH_DEADLINE` the whole download, both named constants in `runtime/src/primitives/fetch_archive.rs`; only `https` is fetched, through reqwest's rustls backend, which implements TLS 1.2 and 1.3 alone; and the certificate chain and hostname are verified against the system trust store.

**Inputs** (`BE-INPUT-003`, `BE-INPUT-004`). The ref that reaches the archive URL is screened before any command carries it: Source resolution accepts only `latest`, `main` or `ductus-v<MAJOR>.<MINOR>.<PATCH>` (`framework/bootstrap/ductus.md`, Source resolution step 2), and the `curl` line passes the URL quoted, as one argument. On the runtime path the `extract-archive` primitive extracts the archive. It refuses an entry with an absolute path or a `..` component, checks each joined path's containment under the destination, and skips symlinks (`runtime/src/primitives/extract_archive.rs`). The `tar -xzf` in the shell specification carries no such check of its own, so it never runs in the primitive's place: a refused entry halts the run (029's task 16), and so does a call that cannot run (029's task 17).

The download-then-extract sequence is deliberate over piping (`curl ... | tar -xzf -`):

- Pipes obscure which command failed — needed for the abort message's `{reason}` field.
- The archive on disk lets the **Post-Write Integrity Check** re-read `ductus.md` cheaply if a corrupted write is detected (no second `curl`).
- Disk pressure is small: the archive plus its extract come to about 1.7 MB, 403,618 bytes compressed and 1,312,690 extracted for `main` at `d56ff370` (fetched from `codeload.github.com` with `curl` and summed from the tarball's member sizes on 2026-11-23).

### Manifest source resolution

Existing manifest tables in ductus.md use source paths like `framework/constitution.md`. The replacement **File Fetching** section says: "for each manifest entry, the local source path is `{framework-root}/{source-path}`", where `{framework-root}` is the extraction's one top-level directory. This requires zero changes to the manifest tables themselves — they continue to list source paths exactly as today, and only the resolution rule changes.

The `framework/bootstrap/ductus.md` self-install row resolves the same way: source path is `framework/bootstrap/ductus.md`, local path is `{framework-root}/framework/bootstrap/ductus.md`. The placeholder-substitution exception (keep `{project}` and `{cli-config-dir}` literal in this file) is unchanged.

### The archive carries only what a run reads

GitHub builds the `codeload.github.com` tarball with `git archive`, which leaves out every path whose `export-ignore` attribute the archived commit's own `.gitattributes` sets (AC14); measured on 2026-11-23, codeload's tarball of `main` at `d56ff370` lists exactly the 78 files `git archive` of that commit lists. `.gitattributes` sets it on everything (`* export-ignore`), unsets it on `framework/` and on the root `.markdownlint-cli2.jsonc`, the one manifest source outside `framework/`, and sets it again on the `framework/` files no run reads: `framework/bootstrap/govern.md`, which pre-rename adopters fetch from `raw.githubusercontent.com`; `framework/runtime-tools.txt`, a generator and test input; `framework/templates/ci/adopter-generators.yml`, which adopters copy by hand; and the maintainer-only `audit` command and its reference. The allow-list form keeps a new path outside `framework/` out by default, the agent's recommendation, adopted by the operator, 2026-11-23. The attribute is read from the archived commit, so the trim reaches `--ref=main` with the commit that adds it and the default source with the next release, and GitHub's release-page source downloads, the same archive, shrink with it.

**The read set is derived, never listed:** every tracked file under `framework/` that `framework/bootstrap/ductus.md` or `framework/bootstrap/ductus-procedure.md` names in a code span, and the source cell of each manifest row (a table row whose first two cells are each one code span), with `{key}` expanded over the Agent Registry's keys, `{id}` over `framework/migrations.toml`'s ids and a glob over the tracked tree, plus those two files, minus each command `scripts/maintainer-only-commands.txt` names and that command's reference. Only sources count: a run reads from the archive only what it resolves against the framework root, so a destination the halves name, which this repository also tracks, is no read, and a glob in prose that is not a `framework/` path matches the adopter's tree, not the archive (the narrowing the agent recommended, adopted by the operator, 2026-11-23). Naming stands in for reading. A run reads only what its instructions name, so the set never omits a file a run reads; a file named for another reason counts as read, which the subtraction covers for the one such pair today.

**The check is audit Family 42**, `scripts/audit/archive-contents.sh`: it lists the regular files `git archive HEAD` emits and fails on each read-set file the archive omits and on each archived file outside the read set. It is a family rather than a runtime primitive because its subject is this repository alone and no adopter runs it, as with Families 16 and 35, which read the same manifest. `git archive` reads the tree, not history, so it runs in a shallow checkout, and `framework-checks.yml` runs `run-all.sh` on every push with no `paths:` filter; step (ac) runs its fixture test, which fails the family in each direction.

### Per-language gitignore fetches stay separate

The **.gitignore** subsection of **Shared Files with conflict handling** fetches per-language patterns from `https://raw.githubusercontent.com/github/gitignore/main/{Language}.gitignore`. Those URLs are not in the governance repo and not in the archive. The replacement **File Fetching** section is silent about them (the .gitignore subsection's own text describes its fetch); the new section explicitly notes only governance-repo files are sourced from the archive. No code change to .gitignore handling.

### Agent registry edits

The `settings_template` value in the registry table is inline JSON. Edit:

- **Claude:** add `Bash(mktemp -d -t ductus-XXXXXX)`, the exact command the Pre-flight Phase runs, after `Bash(ls *)`, and the three `Read(//…/ductus-*/**)` globs the spec's **Permission bootstrap** names. Add no `tar` entry, since `tar` runs any command, and no `curl` entry, since `curl` writes anywhere with `-o` (022's task 18, question 2).

Order matters for readability but not behavior — the bootstrap merge (ductus.md **Permission Setup** step 2) preserves order.

### Configure surface stays unchanged

`framework/bootstrap/configure/claude.md` already denies `Bash(rm -rf *)`, `Bash(*rm -rf *)`, and four other `rm` patterns. Adding a scoped `rm` allow to the bootstrap registry would be overridden by these denies as soon as `/{project}:configure` runs, independently confirming the spec's "let the OS sweep" decision. No edit to `configure/claude.md` is required — it describes the post-adoption full permission set, not bootstrap permissions, and `tar`/`mktemp` are not used by any other slash command (`grep -l -w -e mktemp -e tar framework/commands/*.md` finds none).

### Edge Cases reconciliation

The current ductus.md has an Edge Case bullet: "Curl fails on a single file in the manifest — report the failure and continue with remaining files. Do not abort the entire scaffolding pass." After this change the bullet has two distinct cases:

- **Archive fetch or extract fails** — clean abort, no partial scaffolding (new behavior).
- **A required source file is absent from the extracted archive** — per-entry warning, continue (preserves the "do not abort on a single fetch error" guarantee, just sourced locally).

The bullet is rewritten to cover both.

### Post-Write Integrity Check wording

Current text: "If it does not, the write was corrupted — report the error and re-fetch the file." With the tarball, "re-fetch" is a re-read from the extracted archive — no second `curl`. Wording becomes: "report the error and re-read the file from the extracted archive."

## Affected Files

| File | Action | Purpose |
| --- | --- | --- |
| `framework/bootstrap/ductus.md` | Modify | Update **Agent Registry** `settings_template` values (Claude); replace **File Fetching** section with archive-fetch + extract + per-file resolution; update **Post-Write Integrity Check** wording; rewrite the **Edge Cases** bullet for fetch failures; name `{tempdir}` in the archive abort message (AC6). |
| `framework/bootstrap/govern.md` | Modify | Byte-identical copy of `ductus.md` when 015 shipped; since 049's AC14 the path holds a stub naming the installer |
| `framework/bootstrap/ductus-procedure.md` | Modify | Post-Scaffolding Output names the temp directory (AC6) |
| `.gitattributes` | Modify | `export-ignore` every path no run reads (AC14) |
| `scripts/audit/archive-contents.sh` | Create | Family 42: the archive's files equal the read set (AC14) |
| `scripts/audit/run-all.sh`, `scripts/audit/README.md`, `framework/reference/audit.md` | Modify | Register Family 42 (AC14) |
| `scripts/tests/test-archive-contents.sh` | Create | Fails Family 42 on an omitted read file and on an extra archived file (AC14) |
| `.github/workflows/framework-checks.yml` | Modify | Step (ac) runs the test (AC14) |

The generator (`scripts/gen-claude-commands.sh`) does not need to run because ductus.md is not in its input set.

## Open Questions Resolved

The open questions were resolved during `/ductus:clarify`. See the spec's **Resolved Questions** section for the full record. Summary:

- **Ref pinning** — defer to a later spec. Adopted since by 061.
- **Per-file fallback** — none; archive failure aborts cleanly.
- **`rm` permission scope** — drop `rm` entirely; the OS sweeps the temp directory.

## Trade-offs

- **Disk vs. memory for the archive** — the download-then-extract approach uses about 1.7 MB of temp disk (measured under **Fetch and extract sequencing**). Piping `curl | tar` would skip the disk write but obscure which side failed (needed for the abort message) and force a second `curl` for the integrity-check re-read. The disk cost is negligible; the diagnostic clarity and re-read efficiency are not.
- **Archive ref hardcoded to `main`** — same as the current per-file flow; ref pinning is deferred to a later spec (see Resolved Questions in the spec). Adopted since by 061, which resolves the ref per run and defaults it to the latest release.
- **One-time bootstrap cost** — existing adopters get the new `mktemp` allow entry and `Read` globs on their next routine `/ductus` re-run. The merge logic is additive and idempotent, so no migration step is needed.

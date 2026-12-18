# Shared constitutions

The deep reference for sharing one governance document across several projects. The README's [Shared constitutions](../README.md#shared-constitutions) section covers what the feature is and when you want it; this is where the registry schema, the loading order, the resolution outcomes, and the deliberate limits live.

See [055 — Shared constitution](../specs/055-shared-constitution/spec.md) for the originating spec and [its data model](../specs/055-shared-constitution/data-model.md) for the `[constitutions]` schema.

## The problem it solves

`ductus` ships one constitution to every adopter. That covers rules true for *any* project running the pipeline. It never covered rules true for **one organization's** projects and nobody else's — a house code style, a deployment gate, a review convention, a naming standard.

Before this, an organization had two options and both were bad:

- **Retype the rule into every repo's `AGENTS.md`.** That file is project-owned and ships to nobody, so the rule was written once per repository and drifted independently from then on. Nothing detected the divergence, because from inside any one repo there was nothing to diverge from.
- **Hand-edit `.ductus/constitution.md` and pin it.** Adding the path to `[pinned] files` stops `/ductus` overwriting your edit — and stops it delivering *every future framework update* too. The price of one house rule was all of them.

A shared constitution is a third option that costs neither.

## What belongs in a shared constitution

A shared constitution sits in a gap with a tier on each side, and the test is which of the three a rule is true for.

| True for… | Home |
| --- | --- |
| One of your projects | that project's `AGENTS.md` |
| **Several of your projects, but not everyone's** | **your shared constitution** |
| Any project running the pipeline | contribute it upstream to the framework constitution |

The middle row is the whole point. The top row is why `AGENTS.md` exists and why this feature does not ship a shared one — a convention true across five repositories is not project-only by definition. The bottom row is worth taking seriously rather than treating as theory: if a rule is genuinely true for anyone running `ductus`, putting it in your org's constitution means every other adopter pays to learn it independently, which is the asymmetry the framework's own promotion mechanism exists to close.

**Apply the reword test.** A rule belongs at this tier only if you can state it without naming machinery that only one of your projects has. "Handlers must call `AcmeAuth.verify()` before touching the session store" names one service's class; "every request-handling entry point must authenticate before reading session state" is the same rule at the tier that actually applies. If a rule cannot survive the rewording without losing what makes it actionable, it was a project rule.

Good candidates look like: a house code style with a rationale, a deployment or release gate, a review convention, a naming standard, a decision-record practice, an on-call or incident expectation that shapes how code is written.

**What cannot work here**, as distinct from what is merely a bad fit:

- **Anything that loosens a framework rule.** The framework constitution is a floor. "Skip the review gate for hotfixes" will not take effect and will quietly mislead anyone who reads it.
- **Rule files.** Prose only — IDs, Verification steps, and the `{surface}-{category}-{NNN}` grammar belong to the rule tier, which this feature does not carry. A rule you want `/review` to enforce mechanically stays a per-repo rule file for now.
- **Machine-local or contributor-specific facts.** The document is committed and read by everyone; paths, credentials, and personal tooling preferences are none of its business.

**Writing it:**

- **Own your own section anchors.** You can add `§acme-deploy-gate`; you cannot redefine `§grounding`. Each document owns its anchors, so a citation elsewhere in the framework keeps meaning what it meant.
- **Say who it governs, at the top.** An agent loads it next to the framework constitution with no other context. One opening line naming the organization and who owns the document prevents it being read as a framework document.
- **State the rule *and* its reason.** The framework constitution carries the reasoning for its rules because a rule whose rationale is unstated gets argued with at the worst moment. Yours will be read the same way.
- **Keep it tight.** It is loaded once per session, into the context of every command, alongside a framework constitution that is already large. The cost of a page of exposition is paid on every invocation by every contributor — prefer the rule and its reason to the essay.

## Setting one up

**1. Create the governance repository.** Any git repo will do. Put the document at its **root**, named exactly `constitution.md` — that filename is fixed, not configurable, so that two projects registering the same source cannot end up reading different documents from it.

```text
acme/governance
└── constitution.md
```

The repo needs no `ductus` install, no specs directory, and no pipeline of its own. It is read, never run.

**2. Agree a checkout layout — this is the step teams get wrong.** `.ductus/config.toml` is **committed and team-shared**, so the `path` you register is the path *every* contributor resolves. Use a **relative sibling path** and have everyone clone to the same shape:

```text
~/src/acme/
├── governance/     ← the shared constitution
├── api/            ← path = "../governance"
└── web/            ← path = "../governance"
```

An **absolute path resolves on exactly one machine** and reports `not-checked-out` for everyone else. Record the expected layout in each project's `AGENTS.md` so a new contributor clones correctly the first time — a teammate who clones the governance repo somewhere else is not broken, but they silently run under fewer rules until they notice.

**3. Register it in each project.** Hand-edit `.ductus/config.toml` and commit — this is team-shared config, not local setup:

```toml
[constitutions.acme]
repo = "https://github.com/acme/governance"
path = "../governance"
description = "Acme engineering house rules"
```

**4. Run `/ductus` in each project.** That installs or refreshes the managed block that names each registered constitution: a link block in `AGENTS.md` under every agent, and under Claude Code an import block in `CLAUDE.md` as well. Under Claude Code the import block loads the rules at session start; `/target` loads them for both agents when they are not already loaded, so you can skip it and still be governed. You lose the startup load and the pointer a contributor sees when they open the file.

**5. Verify.** From the project root:

```console
$ ductus resolve-constitutions
{"loaded":[{"alias":"acme","repo":"https://github.com/acme/governance",
  "path":"../governance","document":"../governance/constitution.md",
  "description":"Acme engineering house rules","outcome":"loaded",
  "bytes":57,"over-limit":false}],"skipped":[],"examined":1,
  "duplicate-paths":[],"threshold":{"bytes":50000,"source":"default"},
  "parts":[],"parts-count":0,"form":"inline"}
```

`examined` is the count of registered entries; anything in `skipped` carries the reason it did not resolve. Each loaded document carries its `bytes` against `[artifacts] read-size-bytes`, the `threshold`, and a `warning` naming its own repository as the fix when it is over. `/target` reports the same at the start of a session, and never blocks on the size.

**6. Updating.** Pull the governance repo. There is no pin and no notification — see [Nothing is fetched](#nothing-is-fetched) for why, and for the skew this accepts. If your organization cares about contributors converging, the practical lever is a periodic reminder or a shared setup script, not a `ductus` setting.

## Registering one

Add a `[constitutions.<alias>]` table to `.ductus/config.toml`. This is a hand-edit — there is no `/link`-style command for it, matching `/link`'s own rule that edits to an existing entry stay hand-edits.

```toml
[constitutions.acme]
repo = "https://github.com/acme/governance"
path = "../governance"
description = "Acme engineering house rules"
```

| Field | Required | Meaning |
| --- | --- | --- |
| `<alias>` | yes | A bare TOML key — letters, digits, hyphens, underscores. How the source is named in every report. |
| `repo` | yes | Canonical repository URL. **Identity and navigation only — never fetched.** |
| `path` | yes | Local checkout, relative to the repo root or absolute. `..` is fine; a sibling checkout is the normal case. **The only thing read.** |
| `description` | no | Free text: what this source governs. It changes nothing about which documents load, and it is shown when `/{project}:target` reports the sources it loaded, when it reports one it could **not** load, and in a review's **Unexamined governance** section. Write one: an alias alone does not tell a contributor what a document governs, and it is the missing-checkout message where the note helps most. |

**More than one may be registered**, so an organization-level and a team-level source can layer. They load in alias order — stable across machines, and unaffected by how the TOML happens to be written.

`ductus` reads exactly one file out of a registered checkout: `{path}/constitution.md`. Nothing else. Not its `rules/`, and **not its own `.ductus/config.toml`** — registration is not transitive, so a shared constitution cannot pull in further constitutions. There is no recursion to bound and no cycle to detect.

## Nothing is fetched

This is the design decision everything else follows from. `repo` is recorded verbatim for identity and navigation; `ductus` never requests it. The governance repository is a checkout **you** clone and **you** update, exactly like a `[services]` entry.

That means there is no transport, no authentication story for a private governance repo, no network failure mode, and no proxy configuration. Offline is the normal case, not a degraded one.

It also means there is no version pin. The checkout's own git state *is* the version. **The accepted cost is that contributor skew is silent**: if you pull the governance repo and a teammate does not, you are running under different rules and nothing detects it. Keeping contributors in sync is the organization's job — the same posture `[services]` takes.

## What travels

**Prose only** — the `constitution.md` document. Rule files are explicitly out of scope.

The rule tier has a structurally similar gap (a rule file a project authors registers only in the repo holding it), and a later spec may extend this same registry to a `rules/` directory in the checkout. Nothing here forecloses that. It is simply not what this feature does.

## How it loads

`/ductus` lists each resolved shared document in a managed block in your `AGENTS.md`, and under Claude Code in your `CLAUDE.md` too:

```markdown
<!-- BEGIN ductus:constitutions -->
@../governance/constitution.md
<!-- END ductus:constitutions -->
```

The block's content depends on the file. Claude Code reads `CLAUDE.md` and gets `@path` imports, which **load the documents at session start**, so a session that runs no command still has the rules. `AGENTS.md`, which Pi reads, takes **no import directive at all**, so its block is plain `- See [alias](<path>)` links, the path in angle brackets so a space in it keeps the link whole, which load nothing; Claude Code's `AGENTS.md` carries the same links beside the `CLAUDE.md` imports. Only the region between the markers is rewritten — the rest of your file is preserved byte-for-byte, and the import never touches `.ductus/constitution.md`.

`/ductus:target` loads the shipped constitution and every resolved shared document that is not already in context, **once per session**, so every subsequent command inherits them with no per-command step. A document a `CLAUDE.md` import loaded is not read again. For Pi, which reads `AGENTS.md`, `/ductus:target` is the loading mechanism.

A checkout outside your project directory makes its import an **external** one. Claude Code asks once per project, in an interactive session, to approve external imports. An import that is unapproved, declined, or met in a non-interactive run loads nothing, and `/ductus:target`'s read is what loads the document then. An adopter whose rules file has no block still gets the rules the same way.

## Which document wins

The framework constitution is a **floor**, and where it is silent the more specific source wins. The order, its one exception and the explicit note that **nothing enforces it** are stated once, in [§governance-precedence](../framework/constitution.md#governance-sources-and-which-governs). Prose contradiction is not mechanically detectable; the order is the rule for whoever resolves a disagreement, not a check.

There is also **no per-rule opt-out**. A shared constitution is imported whole, and prose carries no per-statement handle to disable. A project that will not accept one of its rules stops registering that constitution, or takes it up with the publisher. (This differs from rule files, where a project can stand down a whole file via `[[review.disabled-rule-files]]` or one rule via `[[review.disabled-rules]]`.)

## Resolution outcomes

Each registered entry resolves to exactly one outcome.

| Outcome | Condition |
| --- | --- |
| `loaded` | `path` resolves to a directory holding `constitution.md` |
| `not-checked-out` | `path` does not resolve to a directory |
| `no-constitution-document` | `path` resolves, but holds no `constitution.md` |

The two failures are deliberately distinct: cloning nothing and cloning the *wrong* repository are different mistakes, and collapsing them into one message would send you looking in the wrong place.

Neither is an error. A missing checkout is a valid state — correct for any teammate who has not cloned the governance repo yet — so `ductus` **warns and continues**. Blocking would make your pipeline a hard dependency on someone else's repo state.

## A malformed entry halts

The outcomes above are about a checkout. A malformed **entry** is a different thing and carries a different severity: `ductus` halts, naming the offending alias and field, per `CFG-ENV-008`. An entry is malformed when its alias is not a bare TOML key, when `repo` is not URL-shaped (a scheme and a host), or when `path` is empty. The exact rules are stated once in [`framework/bootstrap/ductus.md` §Validating the registry](../framework/bootstrap/ductus.md#project-configuration).

**The asymmetry is the point.** A malformed entry is a mistake in your project's own committed config and is always wrong, so it fails fast. An unresolved checkout is machine-local state that is correct for a teammate who has not cloned yet, so it warns. Collapsing them would tell you to clone a repository when the mistake is in your config — which is what an empty `path` used to do, resolving to your repository root and reporting `no-constitution-document` against a checkout that was never the problem. Fixed in `0.49.3`.

Two consequences worth knowing, because both are more restrictive than they look. An scp-style git address (`git@github.com:acme/gov.git`) carries no scheme — write `ssh://git@github.com/acme/gov.git`. And a `file://` URL resolves to no host, so it is not URL-shaped; `repo` is the **remote** identity and `path` is the local half, so a local location belongs there.

## An unread source is never a clean result

Warning and continuing has an obvious failure mode: the run proceeds under fewer rules than your config declares, and the output looks normal. `ductus` closes that directly.

- **`/ductus:review`** renders an **Unexamined governance** section in `review.md`, naming each source it could not read and its reason. The primitive that writes the report resolves the registry itself, so the section cannot be omitted.
- **`/ductus:analyze`** records the same under `constitution-unresolved` in the `analysis.md` record's `unexamined-by-reason` breakdown, where the pre-`done` gate and any later reader will see it.

This is `QUAL-CLAIM-001` applied to the review's own inputs: a result must distinguish *examined and found nothing* from *could not examine*. A project with nothing registered renders `*None.*` and reads exactly as it did before.

## What it deliberately does not do

- **Fetch anything.** The checkout is yours to obtain and update.
- **Pin a version.** No `ref` field; contributor skew is silent and accepted.
- **Carry rule files or templates.** Prose only.
- **Support a shared `AGENTS.md`.** That file is the project-only tier by definition — a convention true across five repos belongs in a shared constitution, with `AGENTS.md` keeping a pointer.
- **Validate the shared document.** Nothing checks it, and nothing checks the framework's own constitution prose either. Whether your organization's constitution is any good is your organization's problem.
- **Enforce precedence.** Stated, not checked.

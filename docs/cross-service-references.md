# Cross-service references

The deep reference for linking a spec in another service. The README's [Cross-service references](../README.md#cross-service-references) section covers what a reference is and why it never gates anything; this is where the authoring rules, the generator's matching semantics, and the resolution outcomes live.

See [030 — Cross-Service References](../specs/030-cross-service-references/spec.md) for the originating spec and [its data model](../specs/030-cross-service-references/data-model.md) for the `[services]` registry schema.

## Documenting a reference in a spec

You author a reference by writing a **normal inline markdown link** in the spec **body** — nothing goes in the frontmatter, and there is no special syntax. The link's href must be an **absolute `http(s)` URL** whose path contains the target spec's `NNN-slug` directory under the other service's spec root (`specs/` by default) in its repo:

```markdown
Tokens follow the contract in
[api 014-auth-tokens](https://github.com/acme/api/blob/main/specs/014-auth-tokens/spec.md).
```

On the next commit (or any `ductus derive-references --write` run) the derivation harvests that link into the frontmatter:

```yaml
references:
  - service: api      # the [services] alias whose repo matches the URL host
    spec: 014-auth-tokens
```

## What the generator keys on

- **`NNN-slug` is the identity.** A link is to a registered service when it starts with that service's `repo` from `.ductus/config.toml [services]` (the longest one, if two match), followed by its path or by a `/blob/<ref>/`, `/tree/<ref>/`, `/-/blob/<ref>/` or `/-/tree/<ref>/` branch segment, whatever segments the ref holds (`/blob/release/1.2/`); the branch is ignored, so two links to the same spec on different branches collapse to one reference. No URL tells a ref holding `/` from a directory after a one-segment ref, so a ref ends where the spec path below begins: `/blob/main/docs/specs/014-auth-tokens/spec.md` reads as that spec on the branch `main/docs`. A URL matching no registered service is still recorded, with `service: null` (the `unregistered` outcome below).
- **Which links count as a spec.** Where the service is registered and checked out, a link counts when its path, after the repo and any branch ref, begins with a feature-directory segment (`NNN-slug`) directly under that checkout's spec root, whatever follows it, or under any one other segment before a `spec.md` or `spec-and-plan.md`. A link to the spec's `spec.md`, `spec-and-plan.md` or directory is the `{service, spec}` entry above. Any other counting link, a scenario or a plan, a mistyped file name or a wrong root segment, also carries `target`, its path in the service's repo after the branch ref (`target: specs/014-auth-tokens/scenarios/expiry.md`), so it resolves by that path; two links to one scenario are one entry, and a spec and its scenario are two. A link to the service whose path begins otherwise, such as its README, a source file or a file under another directory (`/docs/specs/014-auth-tokens/spec.md`), is plain navigation and stays out, never `service: null`. Where the repo is unregistered, the spec root cannot be read, so only the `spec.md`-anchored shape counts and no entry carries `target`.
- **A run without the checkout keeps what one with it derived.** Where the service is registered but not checked out, the derivation keeps each entry the spec's `references:` block already holds for it while a link in the body still covers it, the link adding no entry of its own, and harvests a link no entry covers by the `spec.md`-anchored rule. So an index a contributor with the checkout derived and committed passes a run that has none, the adopter CI's sync check and a teammate's pre-commit hook included, and the result names each spec holding a link to that service in `not-examined`. A scenario or wrong-root link first written without the checkout gets its `target` entry once a run with the checkout derives it.
- **Absolute URL, not a sibling link.** `[label](../014-auth-tokens/spec.md)` is a *sibling* link and becomes a **dependency** (a different generator, the blocking `dependencies:` graph) — never a cross-service reference. Use the full canonical URL precisely so the two stay distinct.
- **Opt-outs are honored.** A link is **not** harvested if it sits under a `## See also` heading, inside a fenced code block, or on a blockquote (`>`) line. These are the same navigational opt-outs `dependencies:` honors — use them for "see also" links you don't want to register. A link inside an inline code span is not harvested either, an opt-out of `derive-references`' own: a backticked link is an example. (`## References` is deliberately *not* an opt-out: it is the formal body-authored section, and links under it are meant to register.)

## Registering a service

Register a service with `/link` (alias, repo URL, local checkout path, optional description):

```toml
[services.api]
repo = "https://github.com/acme/api"
path = "../api"
description = "owns shared data models"
```

The registry is **required for status resolution, optional for referencing** — an unregistered link is just navigation. Register each repo once: one under two aliases, compared with a trailing `/` and `.git` removed, resolves through one of them silently, and `/analyze` reports it as an Advisory finding. An entry needs both `repo` and `path`: one with either absent or empty, or a config that does not parse, stops every command that reads the registry, naming the file.

## Resolution outcomes

`/status` shows each reference's resolution outcome (and, on `ok`, the linked status); `/analyze` reports a provably broken one as an Advisory finding. The outcome depends on what can be proven:

| Outcome | Meaning |
| --- | --- |
| `ok` | Registered, checkout reachable, target spec resolves — surfaces the linked lifecycle status |
| `unregistered` | The repo matches no `[services]` entry — a plain navigational link; run `/link` to register the service |
| `not-checked-out` | Registered, but the local `path` is missing or unusable, no directory holding the spec root its own config names — `unknown`, never reported as broken |
| `broken` | Registered and reachable, but the target does not resolve: the spec was renamed, moved, deleted or mistyped, or the link's own path (a wrong root segment, a mistyped file name) does not exist — an `/analyze` finding |
| `status-unreadable` | The target exists but its `status` cannot be read, or the link is to another existing file such as a scenario or a plan — `unknown`, the defect is upstream's |

Status resolution runs only where the linked service is already checked out locally; `ductus` never fetches or clones a repo. The target spec is resolved under the **linked service's own** `[paths] specs-root`, read from that checkout's `.ductus/config.toml` — each service may configure its own spec root.

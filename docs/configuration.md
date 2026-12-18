# Configuration

`.ductus/config.toml` is a project's configuration and the store of the decisions `ductus` should not ask again. `/ductus` creates it and keeps it current, so an adopted project always has one, and it is committed, so the whole team shares it. This page lists every section and key `ductus` reads: what each does, its default, and what writes it. The authoritative schema is the installer's [Project Configuration](../framework/bootstrap/ductus.md#project-configuration). A test holds this page to every section and key the runtime recognizes, in both directions, so the page cannot omit one or name one the runtime does not read; another holds that section to them too, apart from the retired `[workflows]` and the legacy `[host] cli-config-dir`.

These rules apply to the whole file:

- **It is optional.** With no file, every key takes its default. While `.ductus/config.toml` is absent, readers fall back to `.govern/config.toml` and then to the root `.govern.toml`, and the newest file that exists wins.
- **A malformed file or value stops what reads it.** A file that does not parse stops `/ductus` with an error naming it, and the other commands that read it halt or warn. A value a key does not accept halts the command that reads that key, naming the setting, the value and the file. Only an absent key takes the default, never a malformed one.
- **An unknown key is named, not an error.** A key `ductus` does not recognize in a section it owns, such as a typo or a key a newer version added, is reported with its section and the file, as `unknown config key: [rules] surface (.ductus/config.toml) — this version of ductus does not read it`, and the run continues. `/status` names every one in the file. `/review` and `/analyze` name those in `[rules]` and `[review]` as they run, and `/clarify`, `/plan` and `/analyze` those in `[artifacts]`; `/ductus` names those in the sections it reads in its summary; and the runtime writes any other to its stderr, which over MCP reaches the server's log rather than the agent. A section `ductus` does not own is never read.
- **A write keeps the rest of the file.** A command that records a decision changes only its own keys or managed block, so comments, ordering and other sections survive.

`/ductus` keeps `[host]`, `[source]`, `[project]` and `[migrations]`, and writes `[rules]` and `[paths]` from the answers it collects on a first adoption, which are yours to edit after; `/review` writes `[review] tech-stack-verified`, and `/link` writes `[services]`. Every other key is yours to write by hand.

## `[host]`

- **`project`** — the slash-command namespace, so the commands run as `/{project}:review` and the rest. Written by `/ductus` on every run, inside a managed block, from `[project] name`. Default: the repository directory's name. To rename it, change `[project] name` and re-run `/ductus`.
- **`cli-config-dir`** — legacy. The agent's config directory (`.claude` or `.pi`) now lives in the gitignored `.ductus/session.toml`, since teammates may use different agents. A project written before that move may still carry it here, and the runtime reads it as a fallback. Default: `.claude`.

## `[source]`

- **`ref`** — where every `/ductus` fetch from the `ductus` repository comes from: `main`, or a release tag such as `ductus-v0.55.0`. Default: absent, which means the latest release. Written by `/ductus --ref=…` inside a managed block, and removed by `--ref=latest`; change it that way rather than by hand. A value outside that grammar halts `/ductus`. See [Choosing the source](../README.md#choosing-the-source).

## `[project]`

The answers `/ductus` collects on a first adoption, read back so each is asked once. Editing one re-runs its scaffolding step on the next `/ductus`, which is how a project is renamed or changes its languages.

- **`name`** — the project's name, from which `[host] project` is written. Default: none; `/ductus` uses its argument, then `[host] project`, and otherwise asks.
- **`description`** — the one-line description written into `AGENTS.md`. Default: none; `/ductus` asks.
- **`languages`** — the primary languages, whose `.gitignore` patterns `/ductus` appends. Default: none; `/ductus` asks.

## `[rules]`

- **`surfaces`** — the rule surfaces the project enforces: `["backend"]`, `["frontend"]`, or both. Set, it takes precedence over the detected stack. `/ductus` installs only the matching rule files and every `-cross` file, which always applies, and `/review` enforces only those. The empty list, `[]`, means cross-only. Default: unset, so `/review` derives the surface from the detected stack and `/ductus` installs every rule file. An unknown member, `"cross"` included, or a value that is not a list halts the command that reads it. `/ductus` asks for it on a first adoption; a surface removed later leaves its rule files in place, no longer updated. See [Which rules load](rules.md#which-rules-load).

## `[paths]`

- **`specs-root`** — the top-level directory that holds every `ductus` artifact: the feature specs, `inbox.md`, `rules/` and the shared docs. Set it to avoid a clash with another tool's directory, such as RSpec's `spec/`. A single directory name of letters, digits, `-` and `_`. Default: `specs`. `/ductus` asks for it on a first adoption, and every command and the runtime resolve it.

## `[pinned]`

- **`files`** — destination paths `/ductus` never overwrites, even files it normally updates, such as a customized `.ductus/constitution.md` or a command file you changed. Name the installed path, with its placeholders resolved. A pinned file is skipped and named in the run's summary, and it is kept when the cleanup of a `ductus`-owned directory would remove it. A file `/ductus` updates outside the project's artifacts, such as a hook, a command file or `.markdownlint-cli2.jsonc`, is no code while unpinned, since `/ductus` overwrites it with its own content; pinning one makes its changes code, owing a review, which under `[review] unreviewed-push = "block"` stops a push until one is committed. Each commit is judged by the pins its own tree holds. Default: nothing is pinned.

```toml
[pinned]
files = [".ductus/constitution.md"]
```

## `[migrations]`

- **`last_applied`** — the newest pre-run migration applied to the project, so `/ductus` runs only newer ones. Default: absent, so the next run applies every active migration, except on a new project or a first adoption, which apply none and record the newest. Written by `/ductus` after each migration; do not edit it by hand.

## `[artifacts]`

- **`read-size-bytes`** — the size in bytes above which an artifact may not be read in one call by an agent's file reader. `/clarify`, `/plan` and `/analyze` warn on each spec artifact over it (`spec.md`, `plan.md`, `tasks.md`, `data-model.md` and each scenario) and name the fixes. It also limits the four project files, `AGENTS.md` and the spec root's `system.md`, `events.md` and `errors.md`, `AGENTS.md` among them though it loads in every session rather than through a file read, and each part a project file moved into its directory under `.ductus/docs/`. `/analyze` warns on one over it, naming `/prune --project` or, for a part, a split, and the shipped pre-commit hook refuses a commit that grows an over-limit one or adds one over it, so a project already over can still commit its way down. `/target` reports each loaded shared constitution's size against it, a primitive result that grows with the corpus moves its lists to a file past it, and `/status`'s view cuts each of its blocks past it, naming a file that holds the whole view on the model path. A whole number of bytes, at least 1. Default: 50,000 bytes. Raise it for a host with a larger read cap, and lower it for a smaller one or for token-dense artifacts. Any other value, or an `[artifacts]` that is not a table, halts the command that reads it, naming the setting, the value and the file. No value switches the warning off: waive one file's finding in `/analyze` instead.

## `[review]`

- **`tech-stack-verified`** — skips `/review`'s check that the `AGENTS.md` Tech Stack section matches the code. `/review` sets it to `true`, with your confirmation, once the check first passes; remove it to have the check run again. A value that is not a boolean halts `/review`. Default: `false`.
- **`re-reads-off`** — switches off `/review`'s fix-round loop, in which an independent agent re-reads the fixes a review makes. The value is the reason, at least 16 characters once trimmed, and each run records it as the waiver of every round the loop would have re-read. An empty value counts as unset, and a malformed one halts `/review`. Default: unset, so the loop runs. See [§Fix-round loop](../framework/reference/review.md#fix-round-loop).
- **`unreviewed-push`** — what code no review is going to read does to a push. `"block"` stops the push at the pre-push hook and fails the CI template's step; `"warn"` prints the same report and lets both pass. A subject the check cannot examine, such as history a shallow clone does not hold, is treated as reported code. Read by `check-unreviewed-code`, which the pre-push hook, the CI template and `/status` run. Any other value halts the check, naming the setting, the value and the file. Default: `"block"`.
- **`commit-tag`** — where a commit's subject names its spec, as a template: literal text matches itself, `{spec}` appears once and holds the spec, and each other `{name}` is a label matching one word, the last one the rest of the subject. Of the text `{spec}` matches, split on commas, the first piece naming a spec is the commit's tag. A project whose host requires `{work item id} - {message}` subjects sets `"{work item id} - {spec}: {message}"`, which tags `123 - 022: correct the parser` with spec 022. The tag only breaks a tie: a commit is attributed to the specs whose directories it touches, to the spec whose task box it checks, or path by path to the one open spec whose plan lists a path, and the tag decides only a commit several spec directories claim that checks no box, and each path of a commit touching no spec directory that no single open plan lists. Each commit is read with the template its own tree holds, so changing the key re-attributes no earlier commit. A value that is not a string, or a template with no `{spec}`, more than one, or a `{` with no `}`, halts each check that reads it, `/review`'s scope and `check-unreviewed-code` among them, where the configuration it ends at holds it; in an earlier commit's tree it reads no tag. Default: `"{kind}({spec}){message}"`, a leading `kind(scope)` such as `feat(083): …`.

### `[[review.disabled-rule-files]]`

Each entry stands one rule file down from `/review`'s selection, whatever stack is detected, and from `/analyze`'s judging, which still reads the file for its rule IDs. Default: none. A malformed entry, one that is not a table, lacks a field, has a field that is not a string, or has a short reason, halts a review or an analysis before any rule file is selected or judged, naming the entry and the field, and the completion gate once a review record names something disabled. See [Which rules load](rules.md#which-rules-load).

- **`file`** — the rule file's name in the rule-file directory, such as `"accessibility-frontend.md"`.
- **`reason`** — why it is stood down, the override's audit trail: at least 16 characters once trimmed.

```toml
[[review.disabled-rule-files]]
file = "accessibility-frontend.md"
reason = "Internal admin UI — WCAG AA enforcement deferred to Q3"
```

### `[[review.disabled-rules]]`

Each entry stands one rule down from `/review`'s and `/analyze`'s judging, whatever its tier, while every other rule of its file is judged. The rule stays citable: its ID still resolves in an analysis's citation check. Each run prints a line naming the rule and its reason. An entry naming a rule no rule file defines prints a warning and changes nothing, a repeated entry is ignored after the first, and an entry whose rule's file is itself disabled or not selected prints a line saying it does nothing. Default: none. A malformed entry, one that is not a table, lacks a field, has a field that is not a string, or has a short reason, halts a review or an analysis before any rule is judged, naming the entry and the field, and the completion gate once a review record names something disabled.

- **`rule`** — the rule's ID, such as `"BE-METRIC-001"`: one rule, never a category prefix such as `"BE-METRIC"`.
- **`reason`** — why it is stood down, the override's audit trail: at least 16 characters once trimmed.

```toml
[[review.disabled-rules]]
rule = "BE-METRIC-001"
reason = "No metrics backend yet; RED metrics planned for Q3"
```

### `[[review.exempt-paths]]`

Each entry names paths that owe no review. `compute-review-scope` leaves a path an entry names out of a spec's scope, and `check-unreviewed-code`, which the pre-push hook, the CI template and `/status` run, out of the code it reports. Each counts the paths each entry left out, and the check's report names each entry with its count, so an exempted path never reads as a reviewed one. A path in the project's artifacts, or one `/ductus` updates and you have not pinned, is no code already and joins no entry's count; any other path joins the first entry in file order that names it. Each commit's paths are judged by the entries its own tree holds, and uncommitted paths by the working tree's, so an entry reaches no commit made before it. A path commits' trees leave out differently, under two entries or under an entry in one and as a path `/ductus` updates in another, is counted once: as your current configuration leaves it out, when that configuration leaves it out too. Default: none. A malformed entry, one that is not a table, lacks a field, has a field that is not a string, has a `path` that is a pattern that does not compile, or has a short reason, halts either primitive and the completion gate, naming the entry and the field; one in an earlier commit's tree exempts nothing there.

- **`path`** — the paths it names, written as a plan's Affected Files entry is: a literal path, a directory ending in `/`, or a pattern of `*` within a segment, `**` across segments, `?` and `{a,b}`.
- **`reason`** — why those paths owe no review, the exemption's audit trail: at least 16 characters once trimmed.

```toml
[[review.exempt-paths]]
path = "src/generated/"
reason = "Generated by the build from schema.proto, never edited by hand"
```

## `[runtime]`

- **`path`** — a `ductus` runtime binary you supply, which `/ductus` uses instead of downloading the pinned release. A Windows host, which has no published binary, sets it to one built from source. Default: unset, so `/ductus` acquires the release. See [Supplying your own binary](runtime.md#supplying-your-own-binary).

## `[constitutions.<alias>]`

A shared constitution is a governance document your organization owns, registered so that one house rule reaches every project. Register one table per source, keyed by an alias of letters, digits, `-` and `_`. More than one may be registered, and each is loaded in alias order. Written by hand. A malformed entry halts `/ductus`, naming the alias and the field, and a `path` that does not resolve only warns. Default: none is registered. See [Shared constitutions](shared-constitution.md).

- **`repo`** — the source's repository URL, with a scheme and a host. It is identity and navigation only, and never fetched.
- **`path`** — the local checkout, relative to the repository root or absolute. Its `constitution.md` is the document read, and nothing else in it.
- **`description`** — optional: what the source governs, shown wherever `ductus` names the source.

## `[services.<alias>]`

The sibling services whose specs this project's specs link to, so that a cross-service reference resolves to the linked spec's lifecycle status. One table per service, keyed by an alias. Written by `/link`: add entries with it rather than by hand. Default: none. See [Registering a service](cross-service-references.md#registering-a-service); the schema is declared in [030's data model](../specs/030-cross-service-references/data-model.md).

- **`repo`** — the service's repository URL, identity only and never fetched.
- **`path`** — the local checkout, read for each linked spec's status.
- **`description`** — optional: what the service is.

## `[workflows]`

Retired. `ductus` reads no key here and reports each one still present as unknown until you remove the section by hand; the `workflows-sunset` recipe in `CHANGELOG.md` describes the removal.

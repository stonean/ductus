---
section: "Scaffolding Steps"
---

# A-language-with-no-template-of-its-name

## Context

`/ductus` asks for the project's primary languages and appends each one's patterns to `.gitignore`, fetched from `https://raw.githubusercontent.com/github/gitignore/main/{Language}.gitignore` (`framework/bootstrap/ductus.md`, the `.gitignore` merge, step 5). GitHub names its templates by ecosystem, not always by language: it has no `TypeScript.gitignore` (404, fetched 2026-11-02), and its `Node.gitignore` is the template a TypeScript or JavaScript project needs.

A real adopter bootstrap for 077's task 10, giving the language TypeScript, fetched that 404 at `ductus-v0.59.11` and on `main` alike, and the subject got no language patterns. The step stated no outcome for a fetch that failed, so a host could halt there or carry on without saying so, and the step's promise that patterns are appended for each primary language was untrue for such a language (077 task 10, owner, 2026-11-02).

## Behavior

A language with no github/gitignore template of its name neither halts the run nor passes in silence. The bootstrap keeps a map from such a language to the template that covers it — TypeScript and JavaScript to `Node` — holding only names a real bootstrap run has fetched and confirmed; a mapped language is fetched under its mapped name. The run's closing summary names every language whose patterns were not appended, with the reason.

## Edge Cases

- **Two languages that resolve to one template**, TypeScript and JavaScript both to `Node`, append it once, in one section headed by the first of them in the order given; the other is covered by it, so the closing summary does not name it (002's task 8; the agent's recommendation, adopted by the operator, 2026-12-08).
- **An unmapped language whose template does not exist** (a 404) is named in the closing summary as having no template of its name, so the operator can name GitHub's template on the next run.
- **A fetch that fails for another reason** (no network, a server error) is reported apart from a template that does not exist, since the repairs differ: retry, or name another language.
- **A re-run** leaves a template's existing section alone whichever name resolving to it heads it, a sibling language's or one since dropped from the list, so it leaves the file as the run before wrote it; a language resolved on a later run adds a section only when none holds its template.
- **A language value that names no template**, one holding anything but letters, digits, spaces and `+ # . -`, is rejected at Collect Project Inputs before any fetch, so no value can make the fetch name another path on that host (owner, 2026-11-17).

## Open Questions

*None — all resolved.*

## Resolved Questions

- **Does a language with no template of its name map to the one that covers it, or is it reported and skipped?** Both: a map in the bootstrap sends TypeScript and JavaScript to `Node`, holding only names a real bootstrap run has fetched and confirmed, and any unmapped language whose fetch fails is reported by name with its reason (owner, 2026-11-12). No artifact in this repository records github/gitignore's template names, and none can be fetched to check here, so a map entry is admitted only on a real run's evidence; the report covers every language the map does not. Rejected: reporting and skipping alone, which leaves the common TypeScript case without patterns until the operator acts; and a map with no report, which leaves an unmapped 404 as silent as it is today.

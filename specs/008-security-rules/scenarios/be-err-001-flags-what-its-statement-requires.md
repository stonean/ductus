---
section: "Two Rule Files"
---

# Be-err-001-flags-what-its-statement-requires

## Context

An adopting project on 0.67.0 reported that `BE-ERR-001`'s Verification asks for more than its Statement. The Statement bars internal detail (stack traces, file paths, database error messages, framework versions) from a production error response and confines verbose errors to non-production environments; it never requires verbose errors anywhere. The Verification required "environment-conditional error formatting" and flagged specs "that do not distinguish environments", so a design that replaces every server error's message in every environment, logging the detail server-side, met the rule and was flagged. A spec author then kept an environment condition the project had decided against, citing this rule as requiring it.

## Behavior

`framework/rules/security-backend.md` states, and `/{project}:analyze` flags accordingly:

- **The commitment.** Any spec or plan that describes error handling MUST commit to production error responses carrying no internal detail, whether by formatting that does not vary with the environment or by environment-conditional formatting.
- **Flagged.** Such a spec or plan that makes no such commitment, or that emits an internal-detail response in a production path, a verbose mode a production request can turn on included.
- **Not flagged.** Formatting that does not vary with the environment and carries no internal detail in any environment.
- **Unchanged.** The Statement, the `CFG-ENV-006` hand-off, and the siblings that name `BE-ERR-001` as the owner of internal detail in a production error response: `configuration-cross.md` `CFG-ENV-006`, `api-backend.md` `BE-ERRENV-001` and `068-api-backend-rules`' spec.

## Edge Cases

- **An environment-conditional design** still meets the commitment, as it met the old one, and a design whose formatting does not vary with the environment, which the old Verification flagged, is no longer flagged: the change removes a finding and adds none.
- **Verbose errors outside production** stay permitted, never required.
- **A spec that drops an environment condition** it kept only for this rule is not flagged for dropping it.

## Open Questions

*None — captured during scenario authoring.*

## Resolved Questions

*None yet.*

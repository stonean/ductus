---
status: clarified
dependencies: []
references:
  - service: api
    spec: 003-user
  - service: api
    spec: 003-user
    target: specs/003-user/scenarios/edge.md
  - service: api
    spec: 003-user
    target: docs/003-user/spec.md
---

# 002 — Targets

Fixture consumer spec whose `references:` index carries `target`, in this
order (spec 030, scenario `malformed-and-scenario-links-are-reported`):

1. [api User model](https://github.com/acme/api/blob/main/specs/003-user/spec.md)
   — **ok**: no `target`, the spec's own file, as in `001-consumer`.
2. [api User edge scenario](https://github.com/acme/api/blob/main/specs/003-user/scenarios/edge.md)
   — **status-unreadable**: the path exists and is a scenario, which holds no
   status.
3. [api User, wrong root](https://github.com/acme/api/blob/main/docs/003-user/spec.md)
   — **broken**: the spec-anchored shape under a root the checkout does not
   have, so the path does not exist.

The body links are illustrative; `resolve-references` reads the derived
`references:` frontmatter index above.

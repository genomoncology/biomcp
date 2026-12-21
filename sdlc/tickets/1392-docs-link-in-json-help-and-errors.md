# 1392 — docs-link-in-json-help-and-errors

Status: COMPLETE.
Landed: 9d8dc94c0546a8e7d85469cdfa1a78c8c12c216b

Milestone: 10

## Outcome

JSON help carries a documentation link on the CLI and in typed MCP. Resolve relative links against the absolute URL from root help. Error replies reach the docs through the help calls in their next steps where those calls fit the existing reply ceilings. The help schema change is additive, and stderr and exit codes stay the same.

## Why

The 1.0 docs reviews of 2026-12-03 (both rounds) list it among the top fixes: Markdown help links to the docs, JSON help and errors don't, and JSON is the default output agents read. It was also on the PM's 1.0 leftovers list ("plain JSON help has no docs link").

## Proof

- Proof: on main, `biomcp help get gene` (JSON) has no docs link. After the change, follow the missing-ID error’s help call and check the URL on the CLI and through typed MCP.
- Proof: `make help-route-check` checks command, topic, section and credential help links against the generated docs pages in Git.
- Proof: `make handoff-check` through `pm job` on the handed-off revision, including the schema compatibility check.

## Changes

- Changes: the help builder and schemas, error follow-ups where the reply budget permits, and cases.

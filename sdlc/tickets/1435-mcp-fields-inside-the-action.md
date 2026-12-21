# 1435 — mcp-fields-inside-the-action

Status: COMPLETE.
Landed: 357b3774c9d8881a64c56871fe2f680b70982a9b

## Outcome

An MCP tool call that puts `fields` inside the action object, as in `trial {"action":"get","get":{"id":"NCT04657003","section":"flow","fields":["record","data.title"]}}`, returns the same projected reply as the call with `fields` beside `action`. The published tool schemas and help show one documented place and accept both.

## Why

Three different models have lost calls to this in three evaluation rounds (2026-12-03, 2026-12-04, and five calls in the [2026-12-09 spot check](../records/2026-12-09-terra-spot-check.md), fault 2). Every other option lives inside the action object; the client rejects the call from the published schema with "get.fields: unknown field" and no hint.

## Starts from

- Starts from: the typed MCP catalog and its input schemas under `crates/biomcp/src/mcp/`, the typed dispatch that turns a tool call into a CLI call, and the tests `typed_dispatch.rs` and `typed_output_schemas.rs`.

## Keeps

- Keeps: `fields` beside `action` keeps working; giving different `fields` in both places is a usage error that says so; the catalog stays within its size limit without raising it; the CLI is unchanged.

## Proof

- Proof: a case through the MCP entry point for the call above that fails on main; a case for the conflicting-values error; the catalog size check; the landing gate.

## PM decision

PM ruling, 2026-12-09 (Relay question 142): no budget is raised. Each action object publishes `fields` as the empty schema so the call is accepted; the typed, described `fields` beside `action` stays the one documented place; the server refuses a nested value that is not a list of names with a usage error, and a case covers it. Reasons: the catalog is a cost every session pays, and the empty schema adds about 12 characters per action instead of 61; the models that hit this already write a list of strings; and the release rule is that no limit is loosened. The `civic_profile` maximum and `minItems` on `id` stay.

Measured on the first attempt (j59909), a typed and described nested list put the full list at 101,913 bytes against 101,108, `get_variant` at 2,421 against 2,400 and `get_drug` at 2,968 against 2,900.
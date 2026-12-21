# 1356 — typed-mcp-catalog-size

Status: COMPLETE.
Landed: ba4da67b5ca6f0b4687f0b2dcd33778e4136f40d

Milestone: 10

## Outcome

The full typed MCP catalog (`serve --tool-mode typed`, also used by the hosted service) costs at most 24,000 o200k tokens. The `tools/list` case fails above its measured size plus at most 5%.

PM ruling, 2026-12-02. Move detailed typed reply schemas to on-demand discovery. Each full-list tool points to the existing help or `biomcp schema` route. Keep structured replies, every input action, option and description, and the compact and single modes. Trim input text only where it repeats information.

## Why

On main c010d5be4, `tools/list` for the full typed catalog is 205,558 bytes for 18 tools; the single-tool default is 12,981 bytes and the compact typed catalog 1,311. The 2026-11-07 record (`sdlc/records/2026-11-07-entity-tool-map.md`) measured 19,405 tokens for the map's 17 tools. An MCP client that loads every tool, such as the `arm-m` eval setup or a chat client without tool search, pays this on every turn, and the 1.0 bar is efficient tools.

## Proof

- Proof: measure the typed catalog in o200k tokens on c010d5be4 and name the parts that grew (descriptions, enums, repeated schemas).
- Proof: a `tools/list` case with a token or byte ceiling for the typed full catalog, passing after the change, with every tool's actions and options still listed.
- Proof: focused checks through `pm job`.

Measured on the M5 with `o200k_base` over the compact UTF-8 `tools` array. The local full list fell from 47,396 tokens and 190,385 bytes (c010d5be4 source, j52423) to 23,637 tokens and 96,294 bytes (j52475). Hosted fell from 45,576 to 22,853 tokens. Compact and single stayed at 276 and 3,957 tokens. The local full-list case ceiling is 101,108 bytes, 5% above the measured bytes rounded down.

Removing each part separately from the old full list showed the size of the repeated output schemas (27,610 tokens), descriptions (9,246 tokens), and enums (4,069 tokens). After the change, input schemas and their descriptions are preserved. Each full-list description ends with the reply schema route, `biomcp schema <id>` with the ID from the reply's `schema` field; command help does not list entity reply schema IDs, so it is not named as a route.

## Starts from

- Starts from: the typed tool generator and the 2026-11-07 entity tool map record.

## Keeps

- Keeps: every action and option reachable; per-tool description ceilings; compact and single modes.

## Changes

- Changes: the generated typed tool schemas and descriptions.

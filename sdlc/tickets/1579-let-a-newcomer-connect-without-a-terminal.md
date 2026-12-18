# 1579 — Let a newcomer connect without a terminal

Status: OPEN.

## Outcome

Someone who has never used a terminal can connect BioMCP to Claude from the front page, and every setup guide explains the two tools they will see.

## Why

A new-user review on dc7a0b3e9, 2026-12-18, found `README.md`, the docs home and the Claude Desktop page all open with terminal steps, while the hosted address and the `.mcpb` download come later or not at all. `use-the-mcp.mdx` and `cursor.mdx` do not name `search_tools`. The drug safety guides never mention `fda-safety-signals`, `fda-dsc`, `fda-drug-recall` or `fda-withdrawn-approvals`. Full notes: /tmp/claude-1000/s/213529304313/scratchpad/reviews/newuser/report.md (copy what you need; it is temporary).

## Starts from

- README.md, `site/src/content/docs/index.mdx`, `getting-started/use-the-mcp.mdx`, the `mcp-clients` pages, `drugs-and-safety.mdx`, `drugs-and-safety/interactions.mdx`.

## Decisions

- PM decision 2026-12-18: put the no-terminal choice first on those entry pages. Name Apple silicon and Intel beside the download names. Show plain chat answers on `use-the-mcp.mdx`, not shell output.
- Say in two sentences what `search_tools` and `call_tool` do. Do not claim how a client handles approvals; that is untested.
- Add one table of the four FDA safety sources with one working command each. Say that a first DDInter read may need `biomcp sync ddinter`, and state its noncommercial terms.
- Use one install line across README and the docs home. List `jq` where a page needs it.
- The hosted service is not launched. Word it so the page is true on release day, and list in the report each line that depends on launch.

## Keeps

- Checked examples, page goals and the site build checks. No private project names.

## Proof

- The site build passes, and each new command was run on the built program.

## Defers

- The search pages, which have their own ticket. JSON `--help` in a terminal.

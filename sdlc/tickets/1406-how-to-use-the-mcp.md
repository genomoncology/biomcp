# 1406 — how-to-use-the-mcp

Status: COMPLETE. Landed on main through ticket 1432 at ead6e69f3, per the PM decision of 2026-12-09. Publishing the site stays Ian's decision.

Milestone: 10

## Outcome

A clinician or researcher who has never used MCP can follow one page from start to a useful answer:

1. What BioMCP's MCP server is, in two sentences.
2. Connect: the hosted service, one copyable address and numbered steps per app (Claude, ChatGPT, others) in each app's own menu names, matching the hosted Start page (hosting 0158). Running your own server: the install command and the client config snippet for Claude Desktop, Claude Code and other stdio clients.
3. First questions to ask, one per main use (a gene or variant, a drug label or safety question, finding trials, literature), each showing what a good answer looks like.
4. How to get better answers: name the source when it matters, read the notices, and know the difference between absent and failed.
5. Troubleshooting: sign-in loops, a missing connector, source keys, and where to get help.

The page sits at the top of the docs site's getting-started path, the README links to it, and llms.txt points to it.

## Why

Ian, 2026-12-04: "Well we are going to need instructions on how to use the MCP. Put that at the top of the list for when we pick back up." The docs site describes the CLI and the self-hosted server, but has no hosted connect steps and no plain walk-through of using BioMCP through an AI app.

## Proof

- Proof: `make site-build docs-check` passes, every command and config snippet on the page runs in docs-check, and a fresh reader review (docs-review skill, one pass) finds a first-time user can connect and ask a first question from the page alone.

## Starts from

- Starts from: the docs branch 0401 (`docs/`), the hosted Start page and connect steps from hosting 0158, the MCP instructions and skill text, and the ChatGPT and client pages.

## Keeps

- Keeps: 0401's done rule (no grading rounds), and no claims about clients not yet tested end to end; say what's tested (hosting 0155 does live client tests).

## Defers

- Defers: live end-to-end client tests (hosting 0155).

## Changes

- Changes: docs pages, the README, llms.txt, and the docs-check example list.

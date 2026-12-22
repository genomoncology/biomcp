---
title: Reference
head:
  - tag: title
    content: "BioMCP reference: commands, sources and MCP tools"
description: Look up every BioMCP command, option, source, setting, MCP tool,
  error code and reply format.
goal: Find the reference page for a command, entity, source, option, exit code
  or MCP tool.
reader: A BioMCP user or agent looking up an exact fact
kind: reference
verified: 2026-12-21
---

Look up a command, a source or a reply field.

- [Commands](/reference/commands/): all 97 commands, one page each.
- [Entities and sections](/reference/entities/): the 19 kinds of record and the parts each one can add.
- [Sources](/reference/data-sources/): the 70 sources, their terms and keys.
- [Configuration settings](/reference/settings/): accepted config.json properties.
- [Global options](/reference/global-options/): options every command accepts.
- [Reply envelope](/reference/envelope/): statuses, source states, reasons, use groups and error codes.
- [Exit codes](/reference/error-codes/): what each exit code means.
- [Glossary](/concepts/glossary/): terms for sources, records and paging.
- [Reply formats](/reference/schemas/): what a reply looks like, with a schema file for each format.
- [Worked examples](/reference/use-cases/): a starting command for each kind of question.
- [Command map from 0.9](/reference/upgrade-map/): what happened to each 0.9 command.
- [MCP tools](/reference/mcp-server/): the 2 tools the server offers.

Run `biomcp help` to discover commands, or `biomcp help get gene` for one command. `biomcp schema ID` prints a reply's JSON schema, such as `biomcp schema biomcp.gene-cards/16`.

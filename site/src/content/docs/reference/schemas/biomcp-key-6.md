---
title: Reply of biomcp help key ncbi (biomcp.key/6)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp help key ncbi: the
  fields of schema biomcp.key/6."
goal: "Parse the biomcp.key/6 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.key/6
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp help key ncbi`](/reference/commands/help-key-ncbi/), [`biomcp help key semantic-scholar`](/reference/commands/help-key-semantic-scholar/), [`biomcp help key orcid`](/reference/commands/help-key-orcid/), [`biomcp help key oncokb`](/reference/commands/help-key-oncokb/), [`biomcp help key alphagenome`](/reference/commands/help-key-alphagenome/), [`biomcp help key nci`](/reference/commands/help-key-nci/) and [`biomcp help key openfda`](/reference/commands/help-key-openfda/) reply with `schema` set to `biomcp.key/6`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.key/6` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_KeyHelp](#reply_keyhelp). `query` holds [Reply_EmptyQuery](/reference/schemas/types/#reply_emptyquery), a shared type. `query` repeats the request as BioMCP read it.

### Reply_KeyHelp

Configuration names for one keyed source; never includes credential values.

| Field | Type | Meaning |
| --- | --- | --- |
| `config` | [Reply_Text](/reference/schemas/types/#reply_text) | Configuration file key path. |
| `docs_url` | string or null | Published documentation, relative to the absolute URL returned by root help. Optional. |
| `environment` | [Reply_Text](/reference/schemas/types/#reply_text) | Environment variable name. |
| `guidance` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Optional source-specific key guidance. Optional. |
| `source` | [Reply_Source](/reference/schemas/types/#reply_source) | Source name. |

## Next

[`biomcp help key ncbi`](/reference/commands/help-key-ncbi/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

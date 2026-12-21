---
title: Reply of biomcp key check (biomcp.key-check/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp key check: the
  fields of schema biomcp.key-check/1."
goal: "Parse the biomcp.key-check/1 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.key-check/1
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp key check`](/reference/commands/key-check/) replies with `schema` set to `biomcp.key-check/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.key-check/1` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_KeyCheck](#reply_keycheck). `query` holds [Reply_EmptyQuery](/reference/schemas/types/#reply_emptyquery), a shared type. `query` repeats the request as BioMCP read it.

### Reply_KeyCheck

The result of checking a source credential with its publisher.

One of these forms:

- `status` is `"working"`: The publisher accepted the authenticated request. Fields: `source` (string).
- `status` is `"rejected"`: The publisher rejected the credential. Fields: `reason` (string), `source` (string).
- `status` is `"could-not-check"`: No conclusion about the credential. Fields: `reason` (string), `source` (string).
- `status` is `"no-key-required"`: The source does not require a credential. Fields: `source` (string).

## Next

[`biomcp key check`](/reference/commands/key-check/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

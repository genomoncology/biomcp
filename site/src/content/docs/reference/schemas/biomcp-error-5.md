---
title: Error reply (biomcp.error/5)
description: "The JSON reply BioMCP 1.0.0 prints for no command (error): the
  fields of schema biomcp.error/5."
goal: "Parse the biomcp.error/5 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.error/5
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. Any command may return `biomcp.error/5` when its arguments or local processing fail. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

Invalid commands and local failures return this error reply.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

 `query` repeats the request as BioMCP read it.

### Other types in this reply

5 more types appear only in this reply: [Reply_ErrorCode](#reply_errorcode), [Reply_ErrorDetail](#reply_errordetail), [Reply_ErrorMessage](#reply_errormessage), [Reply_ErrorSchema](#reply_errorschema), [Reply_ErrorStatus](#reply_errorstatus). Open the list below to read their fields.

<details>
<summary>Fields of the 5 other types</summary>

### Reply_ErrorCode

Stable error codes for command usage, local failures and expired results.

Values: `usage.schema`, `usage.arguments`, `usage.mcp_unavailable`, `usage.unknown_command`, `usage.retired`, `local.failure`, `pool.expired`, `usage.pool_mismatch`, `usage.too_many_pmids`, `usage.too_broad`, `usage.unsupported_filter`.

### Reply_ErrorDetail

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | [Reply_ErrorCode](#reply_errorcode) |  |
| `count` | integer or null | Optional. |
| `message` | [Reply_ErrorMessage](#reply_errormessage) |  |
| `option` | string or null | Optional. |
| `source` | [Reply_Source](/reference/schemas/types/#reply_source) or null | Optional. |
| `unplaced` | list of [Reply_Text](/reference/schemas/types/#reply_text) or null | Chosen `--fields` names with no field to place them in, which the next call leaves out. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Optional. |
| `valid_values` | list of [Reply_Text](/reference/schemas/types/#reply_text) or null | Optional. |
| `valid_values_by_source` | object or null | Accepted gene-validity classification labels by publisher. Optional. |
| `value` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The rejected source exclusion when it names a registered component. Optional. |

### Reply_ErrorMessage

Error guidance. An unknown-option message can include the rejected option name.

Type: string.

### Reply_ErrorSchema

Values: `biomcp.error/5`.

### Reply_ErrorStatus

The status of a command usage error, local failure or expired result.

Values: `usage`, `local`, `expired`.

</details>

## Next

[Reply schemas](/reference/schemas/) lists every reply.

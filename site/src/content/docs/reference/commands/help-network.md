---
title: biomcp help network
description: "The BioMCP 1.0.0 command biomcp help network: Show the network
  settings proxy and ca_bundle."
goal: Look up the arguments, sections and examples of biomcp help network.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help network
kind: reference
verified: 2026-12-04
---

Show the network settings proxy and ca_bundle.
Listed choices accept any letter case; replies use their listed spelling.

## Usage

```text
biomcp help network [OPTIONS] [setting]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `setting` (position 1) | string | no |  | `ca_bundle`, `proxy` | Network setting to describe.<br />Form: help network SETTING; not --setting. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

[Keys and configuration](/getting-started/api-keys/) shows how to set keys and network options. The [commands index](/reference/commands/) lists every command.

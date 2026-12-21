---
title: biomcp key list
description: "The BioMCP 1.0.0 command biomcp key list: Lists the keys BioMCP
  supports and where each one is set, without showing values."
goal: Look up the arguments, sections and examples of biomcp key list.
reader: A BioMCP user or agent checking one command
sidebar:
  label: key list
kind: reference
verified: 2026-12-21
---

List source credentials and their origins without showing values.

## Usage

```text
biomcp key list [OPTIONS]
```

## Examples

```sh
biomcp key list
```

## Reply

The reply is one JSON object. Its format is [`biomcp.registered-keys/6`](/schemas/registered-keys.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Keys and configuration](/getting-started/api-keys/) shows how to set keys and network options. The [commands index](/reference/commands/) lists every command.

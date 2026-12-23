---
title: biomcp version
head:
  - tag: title
    content: biomcp version command reference
description: "biomcp version: Prints the version. The verbose form adds the
  commit, target, configuration path and cache path. See its options, limits and
  reply."
goal: Look up the arguments, sections and examples of biomcp version.
reader: A BioMCP user or agent checking one command
sidebar:
  label: version
kind: reference
verified: 2026-12-21
---

Print version; --verbose adds build and path provenance. No source requests or key reads.
Options are local to the command and independent of source selection.

## Usage

```text
biomcp version [OPTIONS]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--verbose` | boolean | no |  |  | Include commit, target, config and cache paths. Value form: boolean; example: --verbose. |

## Examples

```sh
biomcp version
```

## Next

The [commands index](/reference/commands/) lists every command.

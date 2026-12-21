---
title: biomcp key set
description: "The BioMCP 1.0.0 command biomcp key set: Stores a key for one
  source, read from a hidden prompt or standard input."
goal: Look up the arguments, sections and examples of biomcp key set.
reader: A BioMCP user or agent checking one command
sidebar:
  label: key set
kind: reference
verified: 2026-12-03
---

Register one credential from a no-echo prompt or one standard-input line. Use --config PATH to choose the configuration file.
Listed choices accept any letter case; replies use their listed spelling.
Options are local to the command and independent of source selection.

## Usage

```text
biomcp key set [OPTIONS] <source>
```

See [CA certificates](/reference/commands/help-network-ca_bundle/) for the separate certificate setting.

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--replace` | boolean | no |  | `true`, `false` | Replace an existing stored credential. Value form: boolean; example: --replace. |
| `source` (position 1) | string | yes |  | `ncbi`, `semantic-scholar`, `orcid`, `oncokb`, `alphagenome`, `nci`, `openfda` | Source credential name to register or remove.<br />Form: key set SOURCE; not --source. |

## Examples

```sh
biomcp help key set
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.registered-keys/6`](/reference/schemas/biomcp-registered-keys-6/), whose page lists its fields.

## Next

[Keys and configuration](/getting-started/api-keys/) shows how to set keys and network options. The [commands index](/reference/commands/) lists every command.

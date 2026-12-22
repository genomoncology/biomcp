---
title: biomcp key set
head:
  - tag: title
    content: biomcp key set command reference
description: "biomcp key set: Stores a key for one source, read from a hidden
  prompt or standard input. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp key set.
reader: A BioMCP user or agent checking one command
sidebar:
  label: key set
kind: reference
verified: 2026-12-21
---

Register one credential from a no-echo prompt or one standard-input line. Use --config PATH to choose the configuration file.
Listed choices accept any letter case; replies use their listed spelling.
Options are local to the command and independent of source selection.

## Usage

```text
biomcp key set [OPTIONS] <source>
```

See [company networks](/getting-started/api-keys/config-file/#company-networks) for the separate certificate setting.

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--replace` | boolean | no |  | `true`, `false` | Replace an existing stored credential. Value form: boolean; example: --replace. |
| `source` (position 1) | string | yes |  | `ncbi`, `semantic-scholar`, `orcid`, `oncokb`, `alphagenome`, `nci`, `openfda` | Source credential name to register or remove.<br />Form: key set SOURCE; not --source. |

## Examples

```sh
biomcp help key set
```

## Keys

| Source name | Environment variable | Field in config.json |
| --- | --- | --- |
| `ncbi` | `NCBI_API_KEY` | `keys.ncbi_api_key` |
| `semantic-scholar` | `S2_API_KEY` | `keys.semantic_scholar_api_key` |
| `orcid` | `ORCID_ACCESS_TOKEN` | `keys.orcid_access_token` |
| `oncokb` | `ONCOKB_TOKEN` | `keys.oncokb_api_key` |
| `alphagenome` | `ALPHAGENOME_API_KEY` | `keys.alphagenome_api_key` |
| `nci` | `NCI_API_KEY` | `keys.nci_api_key` |
| `openfda` | `OPENFDA_API_KEY` | `keys.openfda_api_key` |

[Keys and configuration](/getting-started/api-keys/) says which sources need one.

## Reply

The reply is one JSON object. Its format is [`biomcp.registered-keys/6`](/schemas/registered-keys.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Keys and configuration](/getting-started/api-keys/) shows how to set keys and network options. The [commands index](/reference/commands/) lists every command.

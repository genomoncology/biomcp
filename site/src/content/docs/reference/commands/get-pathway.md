---
title: biomcp get pathway
head:
  - tag: title
    content: biomcp get pathway command reference
description: "biomcp get pathway: Reads one Reactome or WikiPathways pathway,
  and optionally its summary, genes or events. See its options, limits and
  reply."
goal: Look up the arguments, sections and examples of biomcp get pathway.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get pathway
kind: reference
verified: 2026-12-21
---

Get human pathway details. Sources: reactome, wikipathways.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get pathway [OPTIONS] <id> [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--fresh` | boolean | no |  |  | Request a new source observation. Value form: boolean; example: --fresh. |
| `--gene-products` | boolean | no |  |  | With the genes or all section: keep only gene-product references, as `pathway genes --gene-products` does. Value form: boolean; example: --gene-products. |
| `--pool` | string | no |  |  | Retained snapshot, when continuing a source relation. Value form: string; example: --[pool](/concepts/glossary/#pool) &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--section-limit` | integer | no | min 1, max 200 |  | Bounded initial section size; each all section has its own first page. Value form: integer; example: --section-limit 2. |
| `--section-offset` | integer | no | min 0 |  | Source relation offset for a selected genes or events section. Value form: integer; example: --section-offset 0. |
| `id` (position 1) | string | yes |  |  | Exact human Reactome or WikiPathways identity without version suffixes. Events need an R-HSA ID.<br />Form: get pathway ID SECTION; not --id. |
| `section` (position 2) | string | no |  | `summary`, `genes`, `events`, `all` | Omit for the card; WikiPathways has summary and genes… (full rule with the sections).<br />Form: get pathway ID SECTION; not --section. |

## Sections

Omit for the card; WikiPathways has summary and genes sections.

| Section | Description |
| --- | --- |
| `summary` | Complete source description. |
| `genes` | Namespaced source participants with exact resolved gene joins. |
| `events` | Source Reactome event objects and unresolved database references. |
| `all` | Each source-supported section's bounded first page. |

## Examples

```sh
biomcp get pathway R-HSA-9652817
```

```sh
biomcp get pathway R-HSA-177929
```

## Reply

The reply is one JSON object. Its format is [`biomcp.pathway-card/12`](/schemas/pathway-card.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Genes and proteins](/genes-and-proteins/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

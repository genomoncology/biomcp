---
title: biomcp help
description: "The BioMCP 1.0.0 command biomcp help: Lists command groups or
  shows help for a command or topic."
goal: Look up the arguments, sections and examples of biomcp help.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help
kind: reference
verified: 2026-12-03
---

Print generated command help.

## Usage

```text
biomcp help [OPTIONS] [COMMAND]
```

## Topics

- [`help exit`](/reference/commands/help-exit/)
- [`help search`](/reference/commands/help-search/)
- [`help get`](/reference/commands/help-get/)
- [`help author`](/reference/commands/help-author/)
- [`help cell-line`](/reference/commands/help-cell-line/)
- [`help protein`](/reference/commands/help-protein/)
- [`help pathway`](/reference/commands/help-pathway/)
- [`help article`](/reference/commands/help-article/)
- [`help trial`](/reference/commands/help-trial/)
- [`help variant`](/reference/commands/help-variant/)
- [`help sync`](/reference/commands/help-sync/)
- [`help skill`](/reference/commands/help-skill/)
- [`help source`](/reference/commands/help-source/)
- [`help version`](/reference/commands/help-version/)
- [`help mcp-config`](/reference/commands/help-mcp-config/)
- [`help health`](/reference/commands/help-health/)
- [`help store`](/reference/commands/help-store/)
- [`help key`](/reference/commands/help-key/)
- [`help serve`](/reference/commands/help-serve/)
- [`help schema`](/reference/commands/help-schema/)
- [`help biomarker`](/reference/commands/help-biomarker/)
- [`help papers`](/reference/commands/help-papers/)
- [`help organization`](/reference/commands/help-organization/)
- [`help assay-count`](/reference/commands/help-assay-count/)
- [`help gwas`](/reference/commands/help-gwas/)
- [`help features`](/reference/commands/help-features/)
- [`help isoforms`](/reference/commands/help-isoforms/)
- [`help domains`](/reference/commands/help-domains/)
- [`help complexes`](/reference/commands/help-complexes/)
- [`help complex-members`](/reference/commands/help-complex-members/)
- [`help structures`](/reference/commands/help-structures/)
- [`help sequence`](/reference/commands/help-sequence/)
- [`help phenotype`](/reference/commands/help-phenotype/)
- [`help genes`](/reference/commands/help-genes/)
- [`help events`](/reference/commands/help-events/)
- [`help study`](/reference/commands/help-study/)
- [`help pgx`](/reference/commands/help-pgx/)
- [`help diagnostic`](/reference/commands/help-diagnostic/)
- [`help adverse-event`](/reference/commands/help-adverse-event/)
- [`help disease`](/reference/commands/help-disease/)
- [`help drug`](/reference/commands/help-drug/)
- [`help gene`](/reference/commands/help-gene/)
- [`help supplement`](/reference/commands/help-supplement/)
- [`help pdf`](/reference/commands/help-pdf/)
- [`help text`](/reference/commands/help-text/)
- [`help citations`](/reference/commands/help-citations/)
- [`help references`](/reference/commands/help-references/)
- [`help citation-evidence`](/reference/commands/help-citation-evidence/)
- [`help recommendations`](/reference/commands/help-recommendations/)
- [`help document`](/reference/commands/help-document/)
- [`help assertions`](/reference/commands/help-assertions/)
- [`help population`](/reference/commands/help-population/)
- [`help recurrence`](/reference/commands/help-recurrence/)
- [`help normalize`](/reference/commands/help-normalize/)
- [`help grant`](/reference/commands/help-grant/)
- [`help help`](/reference/commands/help-help/)
- [`help network`](/reference/commands/help-network/)
- [`help sources`](/reference/commands/help-sources/)
- [`help config`](/reference/commands/help-config/)
- [`help questions`](/reference/commands/help-questions/)
- [`help examples`](/reference/commands/help-examples/)
- [`help relations`](/reference/commands/help-relations/)
- [`help network proxy`](/reference/commands/help-network-proxy/)
- [`help network ca_bundle`](/reference/commands/help-network-ca_bundle/)

## Examples

```sh
biomcp help get gene
biomcp help network ca_bundle
biomcp help get gene --format md
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `command` (position 1) | string | no |  |  | Command path or discovery topic to describe.<br />Form: help COMMAND; not --command. |

## Reply

The reply is one JSON object. Its schema is [`biomcp.help/7`](/reference/schemas/biomcp-help-7/), whose page lists its fields.

## Next

The [commands index](/reference/commands/) lists every command.

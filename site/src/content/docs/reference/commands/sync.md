---
title: biomcp sync
head:
  - tag: title
    content: biomcp sync command reference
description: "biomcp sync: Refreshes a local source bundle or imports a
  supported file. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp sync.
reader: A BioMCP user or agent checking one command
sidebar:
  label: sync
kind: reference
verified: 2026-12-21
---

Synchronize a local source [bundle](/concepts/glossary/#bundle). Most finish in seconds; ddinter takes about a minute and gtr (252 MB) one to five minutes, depending on the connection. Set sync_timeout_seconds in config.json to change the time limit (default 600).
Listed choices accept any letter case; replies use their listed spelling.
Options are local to the command and independent of source selection.

## Usage

```text
biomcp sync [OPTIONS] [bundle]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--file` | string | no |  |  | Import a manually downloaded FDA Purple Book monthly CSV. Purple Book only. Value form: string; example: --file &lt;file&gt; (syntax; replace the placeholder with your retained value). |
| `--xrefs` | boolean | no |  | `true`, `false` | Synchronize the OMIM mapping file. Orphadata only. Value form: boolean; example: --xrefs. |
| `bundle` (position 1) | string | no |  | `hgnc`, `clingen`, `gencc`, `wikipathways`, `cbioportal-studies`, `ema`, `ddinter`, `who-pq`, `gtr`, `who-ivd`, `fda-cdx`, `orphadata`, `purple-book`, `gnomad-constraint-v4.0`, `gnomad-constraint-v4.1`, `fda-safety-signals` | Local source bundle to synchronize.<br />Form: sync BUNDLE; not --bundle. |

## Examples

```sh
biomcp sync hgnc
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.sync/8`](/schemas/sync.json), [`biomcp.wikipathways-sync/5`](/schemas/wikipathways-sync.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Local data](/local-data/) downloads bundles and cleans the store. The [commands index](/reference/commands/) lists every command.

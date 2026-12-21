---
title: Reply of biomcp get pgx (biomcp.pgx-card/6)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get pgx: the fields
  of schema biomcp.pgx-card/6."
goal: "Parse the biomcp.pgx-card/6 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.pgx-card/6
kind: reference
verified: 2026-12-13
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get pgx`](/reference/commands/get-pgx/) replies with `schema` set to `biomcp.pgx-card/6`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.pgx-card/6` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PgxCard](#reply_pgxcard). `query` holds [Reply_PgxGet](/reference/schemas/types/#reply_pgxget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_PgxCard

Compact exact source gene identity, not a selected gene-drug pair.

| Field | Type | Meaning |
| --- | --- | --- |
| `header` | [Reply_PgxHeader](/reference/schemas/types/#reply_pgxheader) | Selected gene and source. |
| `identity` | [Reply_PgxGeneIdentity](#reply_pgxgeneidentity) | [Native](/concepts/glossary/#native) record version is not a dataset release. |

### Other types in this reply

One more type appear only in this reply: [Reply_PgxGeneIdentity](#reply_pgxgeneidentity). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_PgxGeneIdentity

CPIC gene symbol, database cross-references and the lookup method associated with the gene.

| Field | Type | Meaning |
| --- | --- | --- |
| `clinpgxid` | [Reply_ClinPgxAccession](/reference/schemas/types/#reply_clinpgxaccession) or null | ClinPGx accession. Optional. |
| `ensemblid` | [Reply_EnsemblGeneId](/reference/schemas/types/#reply_ensemblgeneid) or null | Ensembl gene accession. Optional. |
| `hgncid` | [Reply_HgncId](/reference/schemas/types/#reply_hgncid) or null | HGNC gene identifier. Optional. |
| `lookupmethod` | string or null | Method CPIC uses to look up the gene result for prescribing guidance. Optional. |
| `ncbiid` | [Reply_NcbiGeneId](/reference/schemas/types/#reply_ncbigeneid) or null | Numeric NCBI Gene identifier. Optional. |
| `symbol` | [Reply_GeneSymbol](/reference/schemas/types/#reply_genesymbol) | Gene symbol supplied by CPIC. |
| `version` | integer or null | Integer revision of this CPIC record. Optional. |

</details>

## Next

[`biomcp get pgx`](/reference/commands/get-pgx/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

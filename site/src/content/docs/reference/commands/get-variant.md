---
title: biomcp get variant
head:
  - tag: title
    content: biomcp get variant command reference
description: "biomcp get variant: Read a variant by rsID, ClinVar ID, CAid or
  HGVS name, with sections such as ClinVar. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp get variant.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get variant
kind: reference
verified: 2026-12-21
---

Get genetic variants. Sources: alphagenome, car, civic, clinvar, dbsnp, erepo, gnomad, gwas, hotspots, mutalyzer, myvariant, oncokb, variantvalidator.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset page the named section, else the candidates; --candidate-limit and --candidate-offset page the candidates when a section is named.

## Usage

```text
biomcp get variant [OPTIONS] <input> [section]...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--build` | string | no |  | `GRCh37`, `GRCh38` | Assembly<br />MyVariant identity assembly defaults to GRCh38; chromosome genomic HGVS requires an explicit build. Value form: string; example: --build GRCh37. |
| `--candidate-limit` | string | no |  |  | The candidates' --limit when a section is named. Value form: string; example: --candidate-limit &lt;candidate-limit&gt; (syntax; replace the placeholder with your retained value). |
| `--candidate-offset` | string | no |  |  | The candidates' --offset when a section is named. Value form: string; example: --candidate-offset &lt;candidate-offset&gt; (syntax; replace the placeholder with your retained value). |
| `--civic-cursor` | string | no |  |  | Cursor<br />Source CIViC cursor, retained unchanged. Only with section civic or all. Value form: string; example: --civic-cursor &lt;cursor from next&gt;. |
| `--civic-kind` | string | no |  | `evidence`, `assertions` | Claims<br />Source CIViC claim collection within the selected profile. Only with section civic or all. Value form: string; example: --civic-kind evidence. |
| `--civic-profile` | integer | no | min 1, max 2147483647 |  | Selected CIViC molecular profile for source claim paging. Only with section civic or all. Value form: integer; example: --civic-profile 12. |
| `--clinvar-kind` | string | no |  | `vcv`, `rcv`, `scv` | Kind<br />ClinVar record kind: vcv, rcv or scv (one row per submission per classification area); the section total counts only that kind. Only with section clinvar or all. Value form: string; example: --clinvar-kind scv. |
| `--disease` | string | no |  |  | Disease<br />CIViC disease name text; CIViC matches it natively against evidence and assertion diseases. Only with section civic or all. Value form: string; example: --disease melanoma. |
| `--drug` | string | no |  |  | Drug<br />CIViC therapy name text; CIViC matches it natively against evidence and assertion therapies. Only with section civic or all. Value form: string; example: --drug trametinib. |
| `--evidence-level` | array | no |  | `A`, `B`, `C`, `D`, `E` | A–E<br />Source CIViC evidence levels; repeat to include several levels.<br />Only with --source civic on get drug, and the civic section on get variant. Value form: repeatable values (repeat the flag); example: --evidence-level A. |
| `--evidence-significance` | string | no |  | `sensitivityresponse`, `resistance`, `better_outcome`, `poor_outcome`, `positive`, `negative`, `na`, `adverse_response`, `pathogenic`, `likely_pathogenic`, `benign`, `likely_benign`, `uncertain_significance`, `reduced_sensitivity`, `gain_of_function`, `loss_of_function`, `unaltered_function`, `neomorphic`, `unknown`, `dominant_negative`, `predisposition`, `protectiveness`, `oncogenicity`, `likely_oncogenic` | Significance<br />Source CIViC evidence significance, such as resistance or sensitivityresponse.<br />Only with --source civic on get drug, and the civic section on get variant. Value form: string; example: --evidence-significance resistance. |
| `--evidence-status` | string | no |  | `accepted`, `submitted`, `rejected` | Status<br />Defaults to accepted and submitted. Also filters assertions.<br />Only with --source civic on get drug, and the civic section on get variant. Value form: string; example: --evidence-status submitted. |
| `--limit` | integer | no | min 1, max 50 |  | Candidate rows per page. Value form: integer; example: --limit 1. |
| `--offset` | integer | no | min 0 |  | Candidate rows to skip in source order. Value form: integer; example: --offset 1. |
| `--resolver` | string | no |  | `car`, `mutalyzer`, `variantvalidator` | Resolver.<br />Resolver for reference-qualified notation; never repairs the input locally. Value form: string; example: --resolver variantvalidator. |
| `--section-limit` | integer | no | min 1, max 50 |  | Rows per named source section page; omitted uses the source default. Value form: integer; example: --section-limit 50. |
| `--section-offset` | integer | no | min 0 |  | Source rows to skip independently of identity candidate paging. Value form: integer; example: --section-offset 0. |
| `--tumor-type` | string | no |  |  | Tumor<br />Explicit tumor context for keyed OncoKB annotation. Value form: string; example: --tumor-type Melanoma. |
| `input` (position 1) | string | yes |  |  | Variant ID, RCV/SCV, or gene and protein. With civic alone, use a CIViC profile ID or exact name.<br />Form: get variant INPUT SECTION...; not --input. |
| `section` (position 2) | array | no |  | `clinvar`, `erepo`, `population`, `gwas`, `civic`, `alphagenome`, `oncokb`, `hotspots`, `predict`, `conservation`, `cosmic`, `all` | Sections.<br />Form: get variant INPUT SECTION...; not --section. |

## Sections

Named source sections; omitted by default. Each calls its own source. all keeps bounded pages and source skips; it never enables a missing key.

| Section | Description |
| --- | --- |
| `clinvar` | ClinVar source assertions. |
| `erepo` | ClinGen source assertions. |
| `population` | Queries gnomad_r4 release 4.1.0 (GRCh38) for nuclear short variants. Mitochondrial, structural, copy-number and tandem-repeat variants are out of scope. |
| `gwas` | GWAS Catalog associations. |
| `civic` | CIViC molecular-profile evidence. |
| `alphagenome` | Keyed AlphaGenome source numeric scorer values. |
| `oncokb` | Keyed OncoKB annotation with explicit tumor context and build. |
| `hotspots` | Cancer Hotspots candidate residue counts; no established exact allele join or clinical actionability. |
| `predict` | MyVariant source predictor scores. |
| `conservation` | MyVariant conservation scores. |
| `cosmic` | Historical COSMIC fragments carried by MyVariant; parent-to-fragment allele identity remains unverified. |
| `all` | Every implemented variant section. |

## Examples

```sh
biomcp get variant clinvar:13961 clinvar
```

```sh
biomcp get variant CA000434 erepo
```

## Reply

The reply is one JSON object. Its format is [`biomcp.variant-card/19`](/schemas/variant-card.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Look up a variant](/how-to/annotate-variants/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

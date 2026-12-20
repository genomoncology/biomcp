---
title: biomcp search drug
description: "The BioMCP 1.0.0 command biomcp search drug: Finds drug records
  using the query and filters the selected source supports."
goal: Look up the arguments, sections and examples of biomcp search drug.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search drug
kind: reference
verified: 2026-12-20
---

Search drugs and medicines by name, source label indication or mechanism of action. Sources: chembl, civic, ddinter, drugsfda, ema, fda-crl, fda-drug-recall, fda-dsc, fda-safety-signals, fda-withdrawn-approvals, mychem, openfda-label, opentargets, purple-book, who-eml, who-pq.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search drug [OPTIONS] [query]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--applicant` | string | no |  |  | Case-insensitive sponsor_name prefix; drug name narrows results. Value form: string; example: 'ALNYLAM PHARMS INC'; only with --source drugsfda. |
| `--application-type` | array | no |  | `nda`, `anda`, `bla` | Application type. nda,bla excludes ANDA.<br />openFDA labels lacking application numbers follow marked not-stated. Value form: repeatable values (repeat the flag); example: 'nda,bla'; only with --source openfda-label or drugsfda. |
| `--approved-from` | string | no |  |  | Earliest original_approval (inclusive YYYY[-MM[-DD]]). Without name/applicant, lists all in range, newest first. Value form: string; example: 2026-11-23; only with --source drugsfda. |
| `--approved-to` | string | no |  |  | Latest original_approval (inclusive YYYY[-MM[-DD]]). Value form: string; example: 2026-11-24; only with --source drugsfda. |
| `--classification` | string | no |  | `Class I`, `Class II`, `Class III` | FDA recall classification. Value form: string; example: 'Class II'; only with --source fda-drug-recall. |
| `--company` | string | no |  |  | CRL sponsor company phrase. Value form: string; example: Genzyme; only with --source fda-crl. |
| `--device` | string | no |  |  | Presentation device (ignores case). Value form: string; example: Autoinjector; only with --source purple-book. |
| `--exact-term` | boolean | no |  |  | Use typed text only (no drug-name widening). Value form: boolean; example: --exact-term. |
| `--firm` | string | no |  |  | Exact phrase in recall firm name. Value form: string; example: Apotex; only with --source fda-drug-recall. |
| `--indication` | string | no |  |  | Exact openFDA Indications and Usage or EMA indication and disease area text. No synonyms. Names narrow results. Value form: string; example: 'tenosynovial giant cell'; only with --source openfda-label or ema. |
| `--initiated-from` | string | no |  |  | Earliest recall initiation day, inclusive (YYYY-MM-DD). Value form: string; example: 2024-01-01; only with --source fda-drug-recall. |
| `--initiated-to` | string | no |  |  | Latest recall initiation day, inclusive (YYYY-MM-DD). Value form: string; example: 2024-12-31; only with --source fda-drug-recall. |
| `--limit` | integer | no | min 1, max 50 |  | Rows per page (Purple Book summaries return all rows). Value form: integer; example: 1. |
| `--mechanism-of-action` | string | no |  |  | Match exact wording, without synonyms or class inference.<br />"Janus kinase" misses Jakafi, whose label says "Janus Associated Kinases". Value form: string; example: CD3; only with --source openfda-label. |
| `--name-selector` | string | no |  | `preferred`, `synonym` | ChEMBL name field. Default: preferred. Value form: string; example: preferred; only with --source chembl. |
| `--name-snapshot` | string | no |  |  | First-page name token. Keep filters unchanged. Value form: string; example: &lt;name-snapshot&gt; (syntax; replace the placeholder with your retained value). |
| `--offset` | integer | no | min 0 |  | Rows to skip (Purple Book: presentation rows only). Value form: integer; example: --offset 1. |
| `--prequalified-from` | string | no |  |  | Earliest prequalification (inclusive YYYY[-MM[-DD]]). Value form: string; example: 2020; only with --source who-pq. |
| `--prequalified-to` | string | no |  |  | Latest prequalification (inclusive YYYY[-MM[-DD]]). Value form: string; example: --prequalified-to 2020; only with --source who-pq. |
| `--presentations` | boolean | no |  |  | Return presentation rows, as do --strength and --device. Value form: boolean; example: --presentations; only with --source purple-book. |
| `--reason` | string | no |  |  | Recall reason phrase. Value form: string; example: 'Lack of Sterility Assurance'; only with --source fda-drug-recall. |
| `--sort` | string | no |  | `newest`, `original-approval` | Drugs@FDA order: newest (latest submission, incl. supplements) or original-approval; recent first, undated last. Default: FDA order. Value form: string; example: newest; only with --source drugsfda. |
| `--source` | string | no |  | `who-pq`, `fda-drug-recall`, `fda-crl`, `mychem`, `chembl`, `opentargets`, `civic`, `openfda-label`, `drugsfda`, `ema`, `ddinter`, `who-eml`, `fda-dsc`, `fda-safety-signals`, `fda-withdrawn-approvals`, `purple-book` | Drug source. An empty name search may retry names from other sources. Value form: string; example: ema. |
| `--status` | string | no |  |  | Exact recall status. Value form: string; example: Ongoing; only with --source fda-drug-recall. |
| `--strength` | string | no |  |  | Presentation strength (ignores case and spaces). Value form: string; example: 50MG/ML; only with --source purple-book. |
| `--therapeutic-area` | string | no |  |  | Therapeutic area, whole words ignoring case. Value form: string; example: oncology; only with --source who-pq. |
| `query` (position 1) | string | no |  |  | Name or text. FDA signals search reports, withdrawals search indications or dates (YYYY[-MM[-DD]]).<br />Optional for safety communications or with recall, WHO, label, applicant or approval filters.<br />Labels and Drugs@FDA try exact names, then words.<br />Text search covers the whole label and cannot be limited to the boxed warning.<br />Recall aliases keep display names.<br />Safety communications match titles, linked names and text.<br />Zero matches does not establish that FDA issued no communication about this drug.<br />FDA index: https://www.fda.gov/drugs/drug-safety-and-availability/drug-safety-communications<br />Form: search drug QUERY; not --query. |

## Sources

`--source` picks the source to ask: [who-pq](/sources/who-prequalification/), [fda-drug-recall](/sources/fda-drug-recall/), [fda-crl](/sources/fda-crl/), [mychem](/sources/mychem/), [chembl](/sources/chembl/), [opentargets](/sources/opentargets/), [civic](/sources/civic/), [openfda-label](/sources/openfda/), [drugsfda](/sources/drugsfda/), [ema](/sources/ema/), [ddinter](/sources/ddinter/), [who-eml](/sources/who-eml/), [fda-dsc](/sources/fda-dsc/), [fda-safety-signals](/sources/fda-safety-signals/), [fda-withdrawn-approvals](/sources/fda-withdrawn-approvals/), [purple-book](/sources/purple-book/).

## Examples

```sh
biomcp search drug Tibsovo --source ema --limit 1
```

```sh
biomcp search drug Tibsovo --source ema --limit 1 --offset 1 --fresh
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.drug-crl-page/1`](/reference/schemas/biomcp-drug-crl-page-1/), [`biomcp.drug-fda-page/9`](/reference/schemas/biomcp-drug-fda-page-9/), [`biomcp.drug-page/9`](/reference/schemas/biomcp-drug-page-9/), [`biomcp.drug-purple-book-page/2`](/reference/schemas/biomcp-drug-purple-book-page-2/), [`biomcp.drug-purple-book-products/2`](/reference/schemas/biomcp-drug-purple-book-products-2/), [`biomcp.drug-recall-page/6`](/reference/schemas/biomcp-drug-recall-page-6/), [`biomcp.drug-safety-communications/2`](/reference/schemas/biomcp-drug-safety-communications-2/), [`biomcp.drug-safety-signal-page/1`](/reference/schemas/biomcp-drug-safety-signal-page-1/), [`biomcp.drug-who-page/7`](/reference/schemas/biomcp-drug-who-page-7/), [`biomcp.drug-withdrawal-page/1`](/reference/schemas/biomcp-drug-withdrawal-page-1/), whose page lists its fields.

## Next

The [drug guide](/user-guide/drug/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

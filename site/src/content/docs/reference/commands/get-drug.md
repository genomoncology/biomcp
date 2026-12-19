---
title: biomcp get drug
description: "The BioMCP 1.0.0 command biomcp get drug: Reads a drug from the
  selected source and can include sections such as its label or approvals."
goal: Look up the arguments, sections and examples of biomcp get drug.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get drug
kind: reference
verified: 2026-12-19
---

Get drug or medicine. Sources: chembl, civic, ddinter, drugsfda, ema, fda-crl, fda-drug-recall, fda-dsc, mychem, openfda-label, opentargets, who-eml, who-pq.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get drug [OPTIONS] <input>...
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--civic-cursor` | string | no |  |  | CIViC cursor. Continue this drug, profile and collection. Only with --source civic. Value form: string; example: --civic-cursor &lt;cursor from next&gt;. |
| `--civic-kind` | string | no |  | `evidence`, `assertions` | CIViC collection. Evidence or assertions in this profile. Only with --source civic. Value form: string; example: --civic-kind assertions. |
| `--civic-profile` | integer | no | min 1, max 2147483647 |  | CIViC profile. Selects a molecular profile for this drug. Only with --source civic. Value form: integer; example: --civic-profile 5117. |
| `--decision-from` | string | no |  |  | From YYYY[-MM[-DD]]. Inclusive. Approvals, label-history or fda-crl. Value form: string; example: --decision-from 2020-08-01; only with --source drugsfda or fda-crl. |
| `--decision-to` | string | no |  |  | To YYYY[-MM[-DD]]. Inclusive. Approvals, label-history or fda-crl. Value form: string; example: --decision-to 2020-08-31; only with --source drugsfda or fda-crl. |
| `--document-id` | string | no |  |  | FDA Letter PDF ID only (not Label PDFs). Use label-history for Label PDFs. Limits: 25 MiB, 100 pages and 6144 escaped bytes per fragment. Reports scans without text.<br />Only with --source drugsfda. Only with section approvals. Value form: string; example: --document-id 64255. |
| `--every-version` | boolean | no |  |  | All label-history versions; omit for binary-halving. Value form: boolean; example: --every-version. |
| `--evidence-level` | array | no |  | `A`, `B`, `C`, `D`, `E` | A–E<br />Source CIViC evidence levels; repeat to include several levels.<br />Only with --source civic on get drug, and the civic section on get variant. Value form: repeatable values (repeat the flag); example: --evidence-level A. |
| `--evidence-significance` | string | no |  | `sensitivityresponse`, `resistance`, `better_outcome`, `poor_outcome`, `positive`, `negative`, `na`, `adverse_response`, `pathogenic`, `likely_pathogenic`, `benign`, `likely_benign`, `uncertain_significance`, `reduced_sensitivity`, `gain_of_function`, `loss_of_function`, `unaltered_function`, `neomorphic`, `unknown`, `dominant_negative`, `predisposition`, `protectiveness`, `oncogenicity`, `likely_oncogenic` | Significance<br />Source CIViC evidence significance, such as resistance or sensitivityresponse.<br />Only with --source civic on get drug, and the civic section on get variant. Value form: string; example: --evidence-significance resistance. |
| `--evidence-status` | string | no |  | `accepted`, `submitted`, `rejected` | Status<br />Defaults to accepted and submitted. Also filters assertions.<br />Only with --source civic on get drug, and the civic section on get variant. Value form: string; example: --evidence-status submitted. |
| `--find` | array | no | max 5 |  | Exact label text. Repeat for OR. Ignore case and whitespace breaks. History also ignores hyphenation.<br />Label: search all fields if no section. Two excerpts per section, up to five named sections and five SPL sets.<br />Only with section label or label-history. Value form: repeatable values (repeat the flag); example: --find vasculitis. |
| `--label-section` | string | no |  |  | Named openFDA section (warnings_and_cautions, adverse_reactions; label takes numbers).<br />Comma-separated. Omit to list fields.<br />Current subsections take :NUMBER or :TITLE, e.g. dosage_and_administration:2.1.<br />warnings_and_precautions reads warnings_and_cautions.<br />For Drugs@FDA history: boxed_warning, indications_and_usage, dosage_forms_and_strengths,<br />contraindications, warnings_and_cautions, adverse_reactions, drug_interactions or<br />use_in_specific_populations (comma-separated).<br />Only with section label or label-history. Value form: string; example: --label-section warnings_and_cautions. |
| `--partner` | string | no |  |  | Interaction partner. Keep pairs matching a DDInter ID or full name (any case). Retry missing names with aliases.<br />Only with section interactions. Value form: string; example: --partner DDInter9005; only with --source ddinter. |
| `--product-number` | string | no |  |  | Application product number. Only with --source drugsfda. Only with section approvals. Value form: string; example: --product-number 001. |
| `--section` | array | no |  | `xrefs`, `targets`, `indications`, `civic`, `label`, `approvals`, `label-history`, `regulatory`, `interactions`, `markets`, `essential-medicines` | Source sections. Value form: repeatable values (repeat the flag); example: --section xrefs. |
| `--section-limit` | integer | no | min 1, max 200 |  | Page size. Max 200: approvals, interactions, label, regulatory, xrefs, essential-medicines, CIViC claims (or mixed).<br />Else 1–50; label-history opens at most 10 PDFs. Value form: integer; example: --section-limit 2. |
| `--section-offset` | integer | no | min 0 |  | Zero-based offset. History search needs --every-version or --limit. Value form: integer; example: --section-offset 35. |
| `--source` | string | no |  | `who-pq`, `fda-drug-recall`, `fda-crl`, `mychem`, `chembl`, `opentargets`, `civic`, `openfda-label`, `drugsfda`, `ema`, `ddinter`, `who-eml`, `fda-dsc` | Omit to infer from section. Identity and mixed sections default to MyChem. Value form: string; example: --source ema. |
| `input` (position 1) | array | yes | min 1, max 20 |  | 1–20 IDs or brand/generic names. Spaces or commas; fda-dsc requires the communication UUID. Keep spaces in WHO references. Exact brands first. Drugs@FDA: NDA/BLA before ANDA, then first approval. EMA: first authorisation. Labels: own name, FDA reference, packager, newest; several products partial; or an application number. Others: search order. Replies list up to 5 alternatives and the total. UUIDs: search drug NAME --source fda-dsc. Salt forms are matched to their parent. A brand spelled as its ingredient is generic. USAN: https://www.ama-assn.org/about/united-states-adopted-names-usan/united-states-adopted-names-naming-guidelines<br />Form: get drug INPUT...; not --input. |

## Sections

Sections; omit for card; label-history lists versions or searches with --find.

| Section | Description |
| --- | --- |
| `xrefs` | Paged identity cross-references and product links. MyChem includes ChEMBL ATC codes. |
| `targets` | Source target and mechanism relations. |
| `indications` | Source indication wording. |
| `civic` | Source CIViC therapy evidence and profile context. |
| `label` | Exact label heading, application numbers and recent major changes. |
| `approvals` | Source application and product history rows. |
| `label-history` | Drugs@FDA and DailyMed label versions newest first; add --find to search label PDFs. |
| `regulatory` | Source-scoped regulator events. |
| `interactions` | DDInter partners and levels (default five per page). `levels` counts pairs across all pages. For management and mechanism text, follow `next` to the openFDA drug_interactions label field. |
| `markets` | One row per market (Drugs@FDA, EMA, WHO prequalification). Use --source for one market. |
| `essential-medicines` | eEML listings: core or complementary, section, indication, date added, therapeutic alternatives and Expert Committee text (default five per page). |

## Sources

`--source` picks the source to ask: [who-pq](/sources/who-prequalification/), [fda-drug-recall](/sources/fda-drug-recall/), [fda-crl](/sources/fda-crl/), [mychem](/sources/mychem/), [chembl](/sources/chembl/), [opentargets](/sources/opentargets/), [civic](/sources/civic/), [openfda-label](/sources/openfda/), [drugsfda](/sources/drugsfda/), [ema](/sources/ema/), [ddinter](/sources/ddinter/), [who-eml](/sources/who-eml/), [fda-dsc](/sources/fda-dsc/).

## Examples

```sh
biomcp get drug EMEA/H/C/000406 --source ema
```

```sh
biomcp get drug EMEA/H/C/000406 regulatory --source ema
```

```sh
biomcp get drug dolutegravir markets
```

```sh
biomcp get drug BLA761445 approvals --source drugsfda
```

```sh
biomcp get drug NDA208065 label-history --source drugsfda \
  --label-section warnings_and_cautions --find vasculitis
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.drug-approvals/10`](/reference/schemas/biomcp-drug-approvals-10/), [`biomcp.drug-batch/1`](/reference/schemas/biomcp-drug-batch-1/), [`biomcp.drug-card/9`](/reference/schemas/biomcp-drug-card-9/), [`biomcp.drug-civic/15`](/reference/schemas/biomcp-drug-civic-15/), [`biomcp.drug-crl-card/1`](/reference/schemas/biomcp-drug-crl-card-1/), [`biomcp.drug-essential-medicines/2`](/reference/schemas/biomcp-drug-essential-medicines-2/), [`biomcp.drug-indications/11`](/reference/schemas/biomcp-drug-indications-11/), [`biomcp.drug-interactions/10`](/reference/schemas/biomcp-drug-interactions-10/), [`biomcp.drug-label-history/2`](/reference/schemas/biomcp-drug-label-history-2/), [`biomcp.drug-label/9`](/reference/schemas/biomcp-drug-label-9/), [`biomcp.drug-markets/3`](/reference/schemas/biomcp-drug-markets-3/), [`biomcp.drug-recall-card/5`](/reference/schemas/biomcp-drug-recall-card-5/), [`biomcp.drug-regulatory/9`](/reference/schemas/biomcp-drug-regulatory-9/), [`biomcp.drug-safety-communication/2`](/reference/schemas/biomcp-drug-safety-communication-2/), [`biomcp.drug-sections/6`](/reference/schemas/biomcp-drug-sections-6/), [`biomcp.drug-targets/10`](/reference/schemas/biomcp-drug-targets-10/), [`biomcp.drug-who-card/5`](/reference/schemas/biomcp-drug-who-card-5/), [`biomcp.drug-xrefs/7`](/reference/schemas/biomcp-drug-xrefs-7/), whose page lists its fields.

## Next

The [drug guide](/user-guide/drug/) shows an example. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

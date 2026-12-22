---
title: biomcp search trial
head:
  - tag: title
    content: biomcp search trial command reference
description: "biomcp search trial: Finds clinical trials with the filters the
  selected registry supports. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp search trial.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search trial
kind: reference
verified: 2026-12-21
---

Search clinical trials. Sources: ctgov, nci.
Listed choices accept any letter case; replies use their listed spelling.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search trial [OPTIONS] [query]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--acronym` | string | no |  |  | Acronym.<br />ClinicalTrials.gov only: search the registry acronym field. Value form: string; example: --acronym SURMOUNT. |
| `--age` | integer | no | min 0 |  | Age in years.<br />ClinicalTrials.gov only; unstated source bounds count as no limit. Value form: integer; example: --age 18. |
| `--arms-for` | string | no |  |  | Arms.<br />ClinicalTrials.gov only. Exact intervention name or alias, ignoring case. Value form: string; example: --arms-for MK-3475. |
| `--biomarker-code` | string | no |  |  | NCIt code.<br />NCI only: exact biomarker in trial criteria such as C96022 (CD274 Gene, PD-L1). Does not establish positivity or eligibility. Value form: string; example: --biomarker-code C96022. |
| `--biomarker-use` | string | no |  | `inclusion`, `exclusion` | NCI criterion.<br />Filter by NCI's source inclusion or exclusion criterion. Check each result's biomarker entry and reported problems. Value form: string; example: --biomarker-use inclusion. |
| `--condition` | array | no | max 5 |  | Disease; NCI needs NCIt.<br />Conditions joined with OR. NCI needs NCIt codes such as C3224 (melanoma); use --condition-id for MONDO or DOID identifiers. Value form: repeatable values (repeat the flag); example: --condition melanoma. |
| `--condition-id` | string | no |  |  | Condition ID.<br />MyDisease resolves exact MONDO or DOID CURIEs. NCI also takes codes such as NCIT:C3224 (melanoma). Value form: string; example: --condition-id NCIT:C3224. |
| `--count-only` | boolean | no |  |  | Total.<br />Source total only; no returned study rows. Value form: boolean; example: --count-only. |
| `--country` | array | no | max 5 | `Afghanistan`, `Aland Islands`, `Albania`, `Algeria`, `American Samoa`, `Andorra`, `Angola`, `Anguilla`, `Antarctica`, `Antigua and Barbuda`, `Argentina`, `Armenia`, `Aruba`, `Australia`, `Austria`, `Azerbaijan`, `Bahrain`, `Bangladesh`, `Barbados`, `Belarus`, `Belgium`, `Belize`, `Benin`, `Bermuda`, `Bhutan`, `Bolivia`, `Bonaire, Saint Eustatius and Saba `, `Bosnia and Herzegovina`, `Botswana`, `Brazil`, `Brunei`, `Bulgaria`, `Burkina Faso`, `Burma`, `Burundi`, `Cabo Verde`, `Cambodia`, `Cameroon`, `Canada`, `Cayman Islands`, `Central African Republic`, `Chad`, `Chile`, `China`, `Christmas Island`, `Colombia`, `Comoros`, `Costa Rica`, `Croatia`, `Cuba`, `Curacao`, `Cyprus`, `Czechia`, `Côte d’Ivoire`, `Democratic Republic of the Congo`, `Denmark`, `Djibouti`, `Dominica`, `Dominican Republic`, `Ecuador`, `Egypt`, `El Salvador`, `Equatorial Guinea`, `Eritrea`, `Estonia`, `Eswatini`, `Ethiopia`, `Faroe Islands`, `Federal Republic of Yugoslavia`, `Fiji`, `Finland`, `France`, `French Guiana`, `French Polynesia`, `French Southern and Antarctic Lands`, `Gabon`, `Georgia`, `Germany`, `Ghana`, `Gibraltar`, `Greece`, `Greenland`, `Grenada`, `Guadeloupe`, `Guam`, `Guatemala`, `Guinea`, `Guinea-Bissau`, `Guyana`, `Haiti`, `Holy See`, `Honduras`, `Hong Kong`, `Hungary`, `Iceland`, `India`, `Indonesia`, `Iran`, `Iraq`, `Ireland`, `Israel`, `Italy`, `Jamaica`, `Japan`, `Jersey`, `Jordan`, `Kazakhstan`, `Kenya`, `Kiribati`, `Kosovo`, `Kuwait`, `Kyrgyzstan`, `Laos`, `Latvia`, `Lebanon`, `Lesotho`, `Liberia`, `Libya`, `Liechtenstein`, `Lithuania`, `Luxembourg`, `Macau`, `Madagascar`, `Malawi`, `Malaysia`, `Maldives`, `Mali`, `Malta`, `Martinique`, `Mauritania`, `Mauritius`, `Mayotte`, `Mexico`, `Micronesia`, `Moldova`, `Monaco`, `Mongolia`, `Montenegro`, `Montserrat`, `Morocco`, `Mozambique`, `Namibia`, `Nepal`, `Netherlands`, `Netherlands Antilles`, `New Caledonia`, `New Zealand`, `Nicaragua`, `Niger`, `Nigeria`, `Niue`, `North Korea`, `North Macedonia`, `Northern Mariana Islands`, `Norway`, `Oman`, `Pakistan`, `Palestinian Territories`, `Panama`, `Papua New Guinea`, `Paraguay`, `Peru`, `Philippines`, `Poland`, `Portugal`, `Puerto Rico`, `Qatar`, `Republic of the Congo`, `Reunion`, `Romania`, `Russia`, `Rwanda`, `Saint Kitts and Nevis`, `Saint Lucia`, `Saint Martin`, `Saint Vincent and the Grenadines`, `Samoa`, `San Marino`, `Saudi Arabia`, `Senegal`, `Serbia`, `Serbia and Montenegro`, `Seychelles`, `Sierra Leone`, `Singapore`, `Slovakia`, `Slovenia`, `Solomon Islands`, `Somalia`, `South Africa`, `South Korea`, `South Sudan`, `Spain`, `Sri Lanka`, `Sudan`, `Suriname`, `Sweden`, `Switzerland`, `Syria`, `Taiwan`, `Tajikistan`, `Tanzania`, `Thailand`, `The Bahamas`, `The Gambia`, `Timor-Leste`, `Togo`, `Trinidad and Tobago`, `Tunisia`, `Turkey (Türkiye)`, `Turkmenistan`, `Uganda`, `Ukraine`, `United Arab Emirates`, `United Kingdom`, `United States`, `United States Minor Outlying Islands`, `Uruguay`, `Uzbekistan`, `Vanuatu`, `Venezuela`, `Vietnam`, `Virgin Islands`, `Yemen`, `Zambia`, `Zimbabwe` | Country label.<br />Exact ClinicalTrials.gov country label; repeat for OR. Trials must list a site in a named country. NCI uses its source country filter. Value form: repeatable values (repeat the flag); example: --country 'United States'. |
| `--criteria` | string | no |  |  | Criteria text.<br />ClinicalTrials.gov only: search registry eligibility text with other variant spellings; no eligibility judgment. Value form: string; example: --criteria 'exact criteria'. |
| `--distance` | string | no |  |  | Radius.<br />ClinicalTrials.gov only: supply units (mi or km). Value form: string; example: --distance 50mi. |
| `--exact-condition` | boolean | no |  |  | Exact condition.<br />Registry match is case-sensitive; BioMCP also searches other letter cases and names them. Support is partial. Value form: boolean; example: --exact-condition. |
| `--exact-term` | boolean | no |  |  | Exact terms.<br />Search typed drug names and variant text as written, without other names or spellings. Value form: boolean; example: --exact-term. |
| `--facility` | string | no |  |  | Facility.<br />Facility phrase; ClinicalTrials.gov broadens after zero exact matches. NCI matches exact names. Cannot combine with radius. Value form: string; example: --facility 'Dana-Farber Cancer Institute'. |
| `--gene` | string | no |  |  | Gene symbol/ID.<br />ClinicalTrials.gov only: resolve one checked gene for registry text discovery; no eligibility judgment. Value form: string; example: --gene BRAF. |
| `--has-results` | boolean | no |  |  | Posted results.<br />ClinicalTrials.gov only: require posted source results. Each row carries has_results. Value form: boolean; example: --has-results. |
| `--id` | string | no |  |  | NCT ID.<br />ClinicalTrials.gov only: exact ID, combined with other filters. Value form: string; example: --id NCT06952504. |
| `--intervention` | array | no | max 5 |  | Intervention.<br />ClinicalTrials.gov only: repeat to join alternatives with OR. Value form: repeatable values (repeat the flag); example: --intervention pembrolizumab. |
| `--keyword` | array | no | max 5 |  | Text; OR.<br />Repeat for ClinicalTrials.gov general text alternatives joined with OR; different filters combine with AND. NCI accepts one keyword. Value form: repeatable values (repeat the flag); example: --keyword survival. |
| `--lat` | string | no |  |  | Latitude.<br />ClinicalTrials.gov only: radius center latitude in degrees. Value form: string; example: --lat 42.3601. |
| `--limit` | integer | no | min 1, max 100 |  | Page size.<br />Headers per page; NCI applies its own lower publisher limit. Value form: integer; example: --limit 1. |
| `--lon` | string | no |  |  | Longitude.<br />ClinicalTrials.gov only: radius center longitude in degrees. Value form: string; example: --lon -71.0589. |
| `--next-page` | string | no |  |  | Page token.<br />ClinicalTrials.gov: follow the returned token, selectors and offset unchanged; unbound tokens need a fresh first page. Value form: string; example: --next-page &lt;next-page&gt; (syntax; replace the placeholder with your retained value). |
| `--official-title` | string | no |  |  | Official title text.<br />ClinicalTrials.gov only: search the registry official title field. Value form: string; example: --official-title 'Reduction of Morbidity and Mortality'. |
| `--offset` | integer | no | min 0 |  | Rows to skip.<br />Zero-based first row. ClinicalTrials.gov reaches at most 5000 by offset, reading the live registry each time; --next-page goes deeper and keeps pages consistent. Value form: integer; example: --offset 0. |
| `--phase` | string | no |  | `early-1`, `1`, `2`, `3`, `4`, `not-applicable`, `1/2`, `2/3`, `NA`, `0`, `I`, `I_II`, `II`, `II_III`, `III`, `IV` | Source phase.<br />ClinicalTrials.gov: 1–4, early-1, not-applicable, 1/2, 2/3 or PHASE3-style labels. 1–3 include combined phases. NCI: NA, 0, I, I_II, II, II_III, III, IV. Value form: string; example: --phase 3. |
| `--sex` | string | no |  | `ALL`, `FEMALE`, `MALE` | Sex.<br />ClinicalTrials.gov only: registry sex facet. Value form: string; example: --sex ALL. |
| `--site-count` | boolean | no |  |  | Site count.<br />ClinicalTrials.gov only: instead of rows, the --limit facilities in the most matched trials, read over every page; names counted as registered, never merged. Value form: boolean; example: --site-count. |
| `--source` | string | no |  | `ctgov`, `nci` | clinicaltrials/nci.<br />Explicit source; defaults to ClinicalTrials.gov and never falls back. Value form: string; example: --source nci. |
| `--sponsor` | string | no |  |  | Sponsor.<br />ClinicalTrials.gov only. Lead name by default. Zero hits broaden. Rare lead matches may suggest a spelling. Value form: string; example: --sponsor 'M.D. Anderson Cancer Center'. |
| `--sponsor-role` | string | no |  | `lead`, `any` | Sponsor role.<br />ClinicalTrials.gov only: lead (default) or any, which adds collaborators; needs --sponsor. Value form: string; example: --sponsor-role any. |
| `--sponsor-type` | string | no |  | `nih`, `fed`, `industry`, `other` | Funding class.<br />ClinicalTrials.gov only: registry sponsor funding category; use --sponsor for a sponsor name. Value form: string; example: --sponsor-type other. |
| `--status` | string | no |  | `ACTIVE_NOT_RECRUITING`, `COMPLETED`, `ENROLLING_BY_INVITATION`, `NOT_YET_RECRUITING`, `RECRUITING`, `SUSPENDED`, `TERMINATED`, `WITHDRAWN`, `AVAILABLE`, `NO_LONGER_AVAILABLE`, `TEMPORARILY_NOT_AVAILABLE`, `APPROVED_FOR_MARKETING`, `WITHHELD`, `UNKNOWN`, `Active`, `Administratively Complete`, `Approved`, `Closed to Accrual`, `Closed to Accrual and Intervention`, `Complete`, `INACTIVE`, `Enrolling by Invitation`, `Temporarily Closed to Accrual`, `Temporarily Closed to Accrual and Intervention`, `Withdrawn` | Source status.<br />Exact source status. NCI: Active, Administratively Complete, Approved, Closed to Accrual, Closed to Accrual and Intervention, Complete, INACTIVE, Enrolling by Invitation, Temporarily Closed to Accrual, Temporarily Closed to Accrual and Intervention, Withdrawn. ClinicalTrials.gov uses registry labels. Value form: string; example: --status RECRUITING. |
| `--study-type` | string | no |  | `INTERVENTIONAL`, `OBSERVATIONAL`, `EXPANDED_ACCESS` | Study type.<br />ClinicalTrials.gov only: exact registry study type. Value form: string; example: --study-type INTERVENTIONAL. |
| `--updated-since` | string | no |  |  | First date.<br />ClinicalTrials.gov only: first included registry update date. Value form: string; example: --updated-since &lt;updated-since&gt; (syntax; replace the placeholder with your retained value). |
| `--updated-until` | string | no |  |  | Last date.<br />ClinicalTrials.gov only: last included registry update date. Value form: string; example: --updated-until &lt;updated-until&gt; (syntax; replace the placeholder with your retained value). |
| `--variant` | string | no |  |  | Variant text.<br />ClinicalTrials.gov only: general text or criteria, with other spellings, and the codon with --gene; no eligibility judgment. Value form: string; example: --variant V600E. |
| `--why-stopped` | string | no |  |  | Stop words.<br />ClinicalTrials.gov only: keep trials whose registry stop reason contains every word. Each row carries why_stopped. Value form: string; example: --why-stopped enrollment. |
| `query` (position 1) | string | no |  |  | Trial text.<br />ClinicalTrials.gov general text. Total counts its matches. Use --acronym or --official-title to search those fields.<br />Form: search trial QUERY; not --query. |

## Sources

`--source` picks the source to ask: [ctgov](/sources/clinicaltrials-gov/), [nci](/sources/nci/).

## Examples

```sh
biomcp search trial --condition melanoma
```

```sh
biomcp search trial --source nci --facility 'Dana-Farber Cancer Institute' \
  --limit 1
```

```sh
biomcp search trial --condition melanoma --intervention pembrolizumab
```

```sh
biomcp search trial --condition melanoma --condition 'lung cancer' \
  --intervention pembrolizumab --intervention nivolumab --keyword survival \
  --keyword 'quality of life' --limit 1
```

## Reply

The reply is one JSON object. Its format is one of [`biomcp.nci-trial-page/17`](/schemas/nci-trial-page.json), [`biomcp.trial-page/21`](/schemas/trial-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[Find clinical trials](/how-to/find-trials/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

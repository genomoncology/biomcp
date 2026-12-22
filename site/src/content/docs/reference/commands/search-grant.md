---
title: biomcp search grant
head:
  - tag: title
    content: biomcp search grant command reference
description: "biomcp search grant: Search NIH RePORTER research grants by topic,
  investigator, organization and fiscal year. See its options, limits and
  reply."
goal: Look up the arguments, sections and examples of biomcp search grant.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search grant
kind: reference
verified: 2026-12-21
---

Search NIH RePORTER research grants by topic, investigator, organization and fiscal year. Sources: nih-reporter.
Options apply to every listed source unless noted.
Paging: --limit and --offset.

## Usage

```text
biomcp search grant [OPTIONS] [query]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--fiscal-year` | integer | no | min 1985, max 2100 |  | One NIH fiscal year, such as 2025; all years by default. Value form: integer; example: --fiscal-year 2025. |
| `--investigator` | string | no |  |  | Principal investigator name, such as "Pasi Janne". Each word matches any part of any investigator's name, so common names find other people; check the profile IDs. Value form: string; example: --investigator 'Pasi Janne'. |
| `--investigator-id` | integer | no | min 0 |  | RePORTER investigator profile ID from `investigators[].profile_id`, such as 1861387. Value form: integer; example: --investigator-id 14892358. |
| `--limit` | integer | no | min 1, max 100 |  | Ten award rows by default, one to 100. Value form: integer; example: --limit 3. |
| `--offset` | integer | no | min 0, max 14999 |  | Award rows to skip in RePORTER's order; RePORTER pages at most 15,000 deep. Value form: integer; example: --offset 68. |
| `--organization` | string | no |  |  | Funded organization name or part of it, as RePORTER spells it, such as "DANA-FARBER". Value form: string; example: --organization DANA-FARBER. |
| `query` (position 1) | string | no |  |  | Words that must all appear in the project title, abstract or terms, such as "KRAS G12C".<br />Form: search grant QUERY; not --query. |

## Examples

```sh
biomcp search grant 'KRAS G12C' --limit 3
```

## Reply

The reply is one JSON object. Its format is [`biomcp.grant-page/2`](/schemas/grant-page.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

[NIH RePORTER](/sources/nih-reporter/) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

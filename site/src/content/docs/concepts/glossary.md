---
title: Glossary
head:
  - tag: title
    content: "Glossary of BioMCP and source terms"
description: "Plain definitions of the words BioMCP uses in its replies and guides, such as source, section, bundle, partial and absent."
goal: Look up the terms used to describe sources, records and paging.
reader: A BioMCP reader checking terminology
kind: reference
verified: 2026-12-08
---

## Registry

A **registry** is an organized list of records. A trial registry lists registered studies. BioMCP's own source registry lists the sources it can read and their settings and terms. See [data sources](/sources/).

## Category

A source **category**, also called a use group, describes how BioMCP classifies the publisher's terms. Individual records or fields can carry their own terms. See [use groups](/sources/#use-groups).

## Continuation

A **continuation** is the information that lets BioMCP pick up a search or read where it stopped. Use the page command from `next` to carry the original filters and position forward.

## Identity card

An **identity card** is the main `get` reply for a record. It identifies the record by its source's ID and gives its basic details. Ask for a section, such as a drug's label, to read more.

## Bundle

A **bundle** is a local copy of a publisher's dataset, such as GTR or HGNC, that BioMCP downloads with `biomcp sync` and reads from the store. A small bundle downloads the first time a command needs it; a large one, such as GTR, waits for you to run `biomcp sync`. See [local data](/local-data/).

## Store

The **store** is the folder where BioMCP keeps what it has downloaded: cached replies, bundles, pools and snapshots. `biomcp store clean` removes expired entries and keeps bundles. See [local data](/local-data/).

## Pool

A **pool** is a search result that BioMCP keeps in the store so that the next page of the same search reads the same rows. Page commands carry its ID as `--pool`. A pool expires; a page command that names an expired pool exits with code 3, and the search must start again. See [troubleshooting](/troubleshooting/#exit-code-3-the-pool-expired).

## Native

**Native** means as the source publishes it: the source's own field names, values, codes, order and totals, before BioMCP adds anything. A native total is the count the source reports, not a count BioMCP made.

## Status

A reply's **status** says how much of the request it answered: `complete`, `partial`, `absent` or `failed`. A **complete** reply holds everything the command needed from the sources that answered; a source skipped on purpose, such as one without a key, can still leave it complete. A **partial** reply holds an answer with a gap: a source failed or answered from an older copy, or part of what was asked for could not be read. Its `incomplete` list names each gap. **Absent** means the sources answered and found no record for the input. **Failed** means no source the command needed answered. See [how status is decided](/reference/envelope/#how-status-is-decided).

## Name resolution

**Name resolution** is how a `get drug` reply turns a typed name into one record. The reply's `name_resolution` says which record it chose, how it ranked the candidates and why, and lists the others it found. See [look up drugs](/drugs-and-safety/#how-a-drug-name-is-resolved).

---
title: biomcp saved changed
head:
  - tag: title
    content: biomcp saved changed command reference
description: "biomcp saved changed: Re-read saved searches and report the record
  IDs each one gained or lost. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp saved changed.
reader: A BioMCP user or agent checking one command
sidebar:
  label: saved changed
kind: reference
verified: 2026-12-21
---

Re-read each saved search from its source, at most once an hour, and report the IDs it gained, lost or changed since its last check.

## Usage

```text
biomcp saved changed [NAME]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `NAME` | string | no |  |  | Saved search name; without it, every saved search. |

## Examples

```sh
biomcp search trial --condition 'uveal melanoma' --phase 3 \
  --save-as uveal-phase3
```

```sh
biomcp saved changed uveal-phase3
```

## Reply

The reply is one JSON object. Its format is [`biomcp.saved/1`](/schemas/saved.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

The [commands index](/reference/commands/) lists every command.

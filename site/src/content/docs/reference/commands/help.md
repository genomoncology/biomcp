---
title: biomcp help
head:
  - tag: title
    content: biomcp help command reference
description: "biomcp help: Lists command groups or shows help for a command or
  topic. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp help.
reader: A BioMCP user or agent checking one command
sidebar:
  label: help
kind: reference
verified: 2026-12-21
---

Print generated command help.

## Usage

```text
biomcp help [OPTIONS] [COMMAND]
```

Name a command to see its arguments, sections and examples, such as `biomcp help get gene`. Its page in the [commands index](/reference/commands/) shows the same help. `biomcp help key SOURCE` names the settings of one key, listed under [set a key](/reference/commands/key-set/#keys).

## Topics

These topics are not commands. Each links to the page here that covers it:

| Topic | What it prints | Page |
| --- | --- | --- |
| `biomcp help config` | Show how to turn sources and source groups off in config.json or with --disable-sources. | [Configuration settings](/reference/settings/) |
| `biomcp help network` | Show the network settings proxy and ca_bundle. | [Company networks](/getting-started/api-keys/config-file/#company-networks) |
| `biomcp help sources` | Show every source and carried field, the groups that turn sources off, and each publisher's terms. | [Data sources](/reference/data-sources/) |
| `biomcp help questions` | List every command by the question it answers. | [Commands](/reference/commands/) |
| `biomcp help relations` | Follow source relationships through a named get section or a search filter. | [Links between records](/reference/entities/#links-between-records) |
| `biomcp help examples` | Show each use case's first call in CLI and typed form. | [Worked examples](/reference/use-cases/) |
| `biomcp help exit` | Show what each exit code means. | [Exit codes](/reference/error-codes/) |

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

The reply is one JSON object. Its format is [`biomcp.help/7`](/schemas/help.json). [Reply formats](/reference/schemas/) explains how to read it.

## Next

The [commands index](/reference/commands/) lists every command.

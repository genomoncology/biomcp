---
title: biomcp skill
head:
  - tag: title
    content: biomcp skill command reference
description: "biomcp skill: Shows the agent guide and worked examples built into
  BioMCP. See its options, limits and reply."
goal: Look up the arguments, sections and examples of biomcp skill.
reader: A BioMCP user or agent checking one command
sidebar:
  label: skill
kind: reference
verified: 2026-12-21
---

Read embedded guidance and worked examples. No source requests. Overview and catalog are bounded by the embedded payload; install and status return one summary. Install writes only inside DIR and refuses symbolic links and parent traversal.

## Usage

```text
biomcp skill [OPTIONS] [COMMAND]
```

## Examples

```sh
biomcp skill list
```

## Next

[Give a shell agent the BioMCP skill](/getting-started/mcp-clients/agent-skill/) installs and checks the skill. The [commands index](/reference/commands/) lists every command.

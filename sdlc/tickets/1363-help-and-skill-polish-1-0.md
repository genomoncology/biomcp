# 1363 — help-and-skill-polish-1-0

Status: COMPLETE.
Landed: 32f2f8a85f812fc2d402544490f970ca94249d9d

Milestone: 10

## Outcome

- Top-level help and each command's help end with the biomcp.org page for that command.
- `biomcp --help --format md` prints Markdown, as `biomcp help --format md` does.
- Bare `biomcp source` prints the source list or its help, not an error.
- No help ends with filler such as "Describe help gene."
- The skill's description says when an agent should load it (biomedical lookups across genes, variants, drugs, trials, diseases and literature, and what the skill adds over the tools). The skill links its use-case files.

## Why

The pre-1.0 docs review found these gaps in help and the skill ([record](../records/2026-12-02-docs-review-before-1-0.md)). An agent decides whether to load the skill from its description alone.

## Proof

- Proof: outside-in CLI cases for each help change; the generated command reference test passes.
- Proof: compact help and the typed catalog stay within their ceilings.

## Starts from

- Starts from: the help renderer, the `source` command, the skill's front matter and index.

## Keeps

- Keeps: every size ceiling.

## Defers

- Defers: nothing.

## Changes

- Changes: help text and rendering, the `source` command, and the skill.

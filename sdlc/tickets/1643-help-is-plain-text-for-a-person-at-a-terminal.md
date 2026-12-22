# 1643 — Help is plain text for a person at a terminal

Status: OPEN.
Kind: feature.
Initiative: 1-0-1
Milestone: 1.0.1.
Worth: A, because Ian asked for it.
Reported by: Ian, December 21, 2026, and [the newcomer test of the released 1.0.0](../records/2026-12-21-newcomer-test-of-1-0-0.md), concern 2.
Files: crates/biomcp/src/help.rs, crates/biomcp/src/help/plain.rs, crates/biomcp/src/view/help.rs, crates/biomcp/src/command/help_response.rs, crates/biomcp/src/output.rs, crates/biomcp/tests/runner/help_contract.rs, release/notes.md
After: 1634
Depends on: 1634

## Outcome

A person who asks for help in a terminal gets a short page they can read. Programs and agents still get today's JSON.

## Why

Ian, December 21, 2026: "BioMCP help should show it in plain text." Today `biomcp --help` prints about 250 lines of JSON. `--format md` isn't a page for people either: it opens with a line of codes for each entity, and tables show `&#10;`.

## Decisions

- Plain text shows only when standard output is a terminal and the caller gave no `--format`. A pipe, a file, `--format json` and MCP get exactly today's JSON. `--format md` is unchanged. A default format in the config file counts as the caller's choice.
- **The release notes say so:** help is plain text in a terminal, while pipes, files, `--format json` and MCP keep the JSON. An agent that runs commands inside a terminal session adds `--format json`.
- It covers `biomcp --help`, `biomcp help`, `biomcp COMMAND --help` and `biomcp help COMMAND`. Every other command still prints JSON by default, in a terminal too.
- It is made from the same grammar as the JSON, never written by hand twice.
- The first page fits one 80 by 40 screen: one sentence on what BioMCP is, how to write a command, the entities grouped by what people look for, four examples, and where to read more. No source codes.
- A command's page gives one sentence, the usage line, the common options with one line each, two examples, and how to see every option. It wraps to the terminal's width.
- Plain text only: no colour and no pager.
- [What a command prints](../decisions/what-does-a-command-print.md) holds the rule and Ian's words.

The first page should read about like this:

```text
BioMCP finds biomedical records in public sources.

Usage:  biomcp search ENTITY [words] [options]
        biomcp get ENTITY ID [section] [options]

Genes and variants    gene, variant, protein, pathway, gwas
Treatment             drug, trial, pgx, diagnostic, adverse-event
Disease               disease, phenotype, biomarker
Research              article, author, study, grant, organization, cell-line

Examples:
  biomcp get gene BRAF
  biomcp search trial --condition melanoma --status recruiting
  biomcp get drug warfarin label --label-section boxed_warning
  biomcp search article "KRAS G12C resistance"

More:   biomcp help ENTITY     what you can ask about one entity
        biomcp help examples   more commands to copy
        https://biomcp.org
```

## Starts from

`crates/biomcp/src/help.rs` and `help/`, `crates/biomcp/src/view/help.rs`, `crates/biomcp/src/command/help_response.rs`, `crates/biomcp/src/output.rs`.

## Keeps

Every byte of the JSON help, the MCP tools' text, the website's command reference, exit codes, and what bare `biomcp` prints.

## Proof

- In a test terminal of 80 by 40, `biomcp --help` fits the screen and contains no `{`, no `&#10;` and no source code list. It fails today.
- The same command through a pipe, and with `--format json` in the terminal, matches today's recorded JSON byte for byte.
- Every entity the grammar lists appears once on the first page, so a new one can't be forgotten.
- Every example on the page parses.
- `release/notes.md` holds the lines above.

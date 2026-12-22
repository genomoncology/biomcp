# 1643 — Help is plain text for a person at a terminal

Status: COMPLETE.
Landed: 463f00179e607f9831d937a83583a1b8d22b9da7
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

## Report

Built December 22, 2026, on commit bacb28d4b. In a terminal, with no format chosen, help is now plain text. `crates/biomcp/src/help/plain.rs` lays each page out from the same reply that JSON help prints, and `help/plain/layout.rs` wraps it.

`biomcp --help`, as a terminal of 80 by 40 shows it (22 lines):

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

Other commands: sync, skill, source, version, mcp-config, health, store, key,
  serve, schema, saved.
```

`biomcp help search trial`, in the same terminal (33 lines):

```text
Search clinical trials.

Usage:  biomcp search trial [QUERY] [options]

Common options:
  QUERY                         Trial text. ClinicalTrials.gov general text.
  --condition melanoma          Disease; NCI needs NCIt.
  --limit 1                     Page size. Headers per page; NCI applies its own
                                lower publisher limit.
  --intervention pembrolizumab  Intervention. ClinicalTrials.gov only: repeat to
                                join alternatives with OR.
  --gene BRAF                   Gene symbol/ID. ClinicalTrials.gov only: resolve
                                one checked gene for registry text discovery; no
                                eligibility judgment.
  --phase 3                     Source phase. ClinicalTrials.gov: 1–4, early-1,
                                not-applicable, 1/2, 2/3 or PHASE3-style labels.
                                1–3 include combined phases.
  --source nci                  clinicaltrials/nci. Explicit source; defaults to
                                ClinicalTrials.gov and never falls back.
  --sponsor VALUE               Sponsor. ClinicalTrials.gov only.
  --status VALUE                Source status. Exact source status.
  --count-only                  Total. Source total only; no returned study
                                rows.
  --exact-term                  Exact terms. Search typed drug names and variant
                                text as written, without other names or
                                spellings.

Examples:
  biomcp search trial --condition melanoma
  biomcp search trial --condition melanoma --intervention pembrolizumab

More:   biomcp help search trial --format md   every option and value
        https://biomcp.org/reference/commands/search-trial/
```

### Proof

- **Red:** in an 80-column test terminal, main at 902857256 prints 145 lines of JSON for `biomcp --help`, the widest 3,734 characters.
- **Green:** `quick cargo test -p biomcp --test cases -- schema-discovery/help-in-a-terminal` runs the program in a terminal of 80 by 40. It checks that the first page fits, holds no `{`, `&#10;` or source codes, and lists every entity once. It also checks that `--format json`, `--format md` and a `format` in the config file each print what a pipe gets.
- **Examples:** `plain_help_pages_fit_and_their_examples_parse` runs each command's page and the entity pages. Every example goes through the parser, and every other line fits 80 columns.
- **JSON unchanged:** main's program and this one gave the same bytes, exit codes and error text for 2,377 command lines through a pipe: 396 help paths with `help X` and `X --help`, each plain, with `--format json` and with `--format md`, plus bare `biomcp`. The tool lists and the help reply for all 396 paths were also the same over MCP, in its compact, typed and single modes.
- **Checks on bacb28d4b, all through `quick`:** formatting and lint are clean. The program's own 30 tests and the 7 ratchets pass, and so do the cases whose names hold `help` (80), `mcp-parity` (173), `schema-discovery` (20), `saved` (16) and `key-registration` (8). Some cases match two names. No full handoff check ran: the PM cancelled it while it was queued, because the build machine was overloaded. The compatibility check from ticket 1654 has not run on this branch.

### Choices

- **Common options** are the ten that the recorded examples and the first page use most. Each shows the example value from its own description.
- **Wording comes from the grammar.** Some of it is terse or technical, such as "Disease; NCI needs NCIt." Changing it would change the JSON, so it stays.
- **Some option lines wrap to two or three lines.** One-word labels such as "Total." said too little, so they take the next sentence too.
- **One line on the first page isn't in the ticket:** "Other commands", from the grammar. Without it nothing leads a person to `key`, `serve` or `saved`.
- **Some pages show one example,** such as `health` and `sync`, because the grammar has no second one that fits and parses. `get author` had none, so its two are written in `plain.rs`.
- **`biomcp get drug label --help`** shows the whole `get drug` page, as its JSON does. `biomcp help get drug label` shows the section's page.
- **Help topics** such as `help sources` and `help config` print the text they already had, wrapped. `help sources` runs to 189 lines.
- **Windows** wraps at 80 columns, because reading the width there needs another dependency.
- `output.rs` and `view/` are unchanged.
- **Tool friction:** `python3 scripts/landing_gate.py --help` has no help. It starts the landing gate.

### Review

- **Fixed:** help for one section, such as `biomcp help get disease genes`, could print an example that BioMCP refuses. 34 of the 301 examples on 196 pages were refused. Each example now passes the program's own checks, and the page test covers every section of `get`.
- **Left:** eight sections that need extra options, such as `get adverse-event rxcui`, show a working example of the parent command.
- **Fixed:** `docs/reference/commands.md` said that `--help` returns JSON by default.
- **Checked again after the fixes:** 661 piped help command lines and three MCP modes give main's bytes at 902857256.

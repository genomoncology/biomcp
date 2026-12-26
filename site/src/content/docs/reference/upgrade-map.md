---
title: Command map from 0.9 to 1.0
head:
  - tag: title
    content: Map old BioMCP commands to current ones
description: Find an old BioMCP command and see whether it was kept, renamed or
  dropped, and what to run instead.
goal: Find what happened to one 0.9 command or option in BioMCP 1.0.
reader: A BioMCP 0.9 user moving scripts or agents to 1.0
kind: reference
verified: 2026-12-24
---

This map lists 110 BioMCP 0.9 commands and their outcome in 1.0.3: 69 ported or renamed, 37 dropped, 4 deferred. [Upgrading from 0.9](/upgrade-from-0-9/) explains the main changes.

Add `biomcp` before the commands in the table. Dropped commands have no equivalent. Deferred commands and options are unavailable in 1.0.

| 0.9 command | 1.0 command | Outcome | Dropped options | Deferred options |
| --- | --- | --- | --- | --- |
| `search adverse-event` | `search adverse-event TEXT` or `search adverse-event TEXT --source maude` | Ported or renamed | `--outcome`, `--suspect-only`, `--sex`, `--age-min`, `--age-max`, `--reporter`, `--count`, `--classification` | — |
| `get adverse-event` | `get adverse-event ID --source SOURCE [SECTION]` | Ported or renamed | — | — |
| `drug adverse-events` | Unavailable | Dropped | `--reaction`, `--outcome`, `--serious`, `--date-from`, `--date-to`, `--suspect-only`, `--sex`, `--age-min`, `--age-max`, `--reporter`, `--count`, `--type`, `--limit`, `--offset` | — |
| `search article` | `search article TEXT` | Ported or renamed | `--ranking-mode`, `--weight-semantic`, `--weight-lexical`, `--weight-citations`, `--weight-position`, `--max-per-source`, `--session`, `--debug-plan`, `--full` | — |
| `get article` | `get article ID [SECTION...]`, `article text ID`, `article pdf ID --save PATH` or `article supplement ID FILE` | Ported or renamed | `--asset-view`, `--asset-limit`, `--asset-offset` | — |
| `article authors` | `get article ID` or `get article ID indexing` | Ported or renamed | — | — |
| `article entities` | `get article ID annotations` | Ported or renamed | `--limit`, `--full` | — |
| `article batch` | `get article ID1 ID2 ...` | Ported or renamed | — | — |
| `article citations` | `article citations ID --source semantic-scholar` | Ported or renamed | — | — |
| `article references` | `article references ID --source semantic-scholar` | Ported or renamed | — | — |
| `article citation-evidence` | `article citation-evidence CITING CITED [--fulltext]` | Ported or renamed | — | — |
| `article supplement-search` | `article supplement ID FILE --find TEXT` | Ported or renamed | — | — |
| `article recommendations` | `article recommendations ID [--negative ID]` | Ported or renamed | — | — |
| `variant articles` | `search article --gene SYMBOL --variant CHANGE` | Ported or renamed | `--input`, `--debug-plan`, `--verify-identity`, `--confirmed-only`, `--strategy` | — |
| `disease articles` | `search article --disease TEXT` | Ported or renamed | — | — |
| `search author` | `search author TEXT` | Ported or renamed | `--query` | — |
| `get author` | `get author semantic-scholar:ID` or `get author orcid:ID` | Ported or renamed | — | — |
| `author papers` | `author papers PROVIDER:ID` | Ported or renamed | — | — |
| `search cell-line` | `search cell-line TEXT` | Ported or renamed | `--query` | — |
| `get cell-line` | `get cell-line ACCESSION [SECTION]` | Ported or renamed | — | — |
| `cell-line drug-response` | Unavailable | Deferred | — | `--dataset`, `--limit`, `--offset` |
| `cache clean` | `store clean` | Ported or renamed | `--dry-run`, `--max-age`, `--max-size` | — |
| `chart bar` | Unavailable | Dropped | — | — |
| `chart box` | Unavailable | Dropped | — | — |
| `chart density` | Unavailable | Dropped | — | — |
| `chart heatmap` | Unavailable | Dropped | — | — |
| `chart histogram` | Unavailable | Dropped | — | — |
| `chart pie` | Unavailable | Dropped | — | — |
| `chart ridgeline` | Unavailable | Dropped | — | — |
| `chart scatter` | Unavailable | Dropped | — | — |
| `chart stacked-bar` | Unavailable | Dropped | — | — |
| `chart survival` | Unavailable | Dropped | — | — |
| `chart violin` | Unavailable | Dropped | — | — |
| `chart waterfall` | Unavailable | Dropped | — | — |
| `discover` | Unavailable | Dropped | `--full`, `--limit`, `--offset`, `--search` | — |
| `gencc sync` | `sync gencc` | Ported or renamed | — | — |
| `serve-http` | `serve --http ADDR --allow-host HOST` | Ported or renamed | `--unsafe-allow-any-host` | — |
| `skill install` | `skill install DIR` | Ported or renamed | — | — |
| `skill list` | `skill list` | Ported or renamed | — | — |
| `skill render` | `skill render` | Ported or renamed | — | — |
| `skill status` | `skill status DIR` | Ported or renamed | — | — |
| `list` | Unavailable | Dropped | — | — |
| `search all` | Unavailable | Dropped | `--counts-only`, `--debug-plan`, `--disease`, `--drug`, `--gene`, `--keyword`, `--limit`, `--since`, `--variant` | — |
| `cache clear` | Unavailable | Dropped | `--yes` | — |
| `cache path` | Unavailable | Dropped | — | — |
| `cache stats` | Unavailable | Dropped | — | — |
| `health` | `health` | Ported or renamed | `--api`, `--apis-only`, `--fail-on-error` | — |
| `mcp tools` | Unavailable | Dropped | — | — |
| `mcp-config` | `mcp-config` | Ported or renamed | `--absolute-path` | — |
| `version` | `version` or `version --verbose` | Ported or renamed | — | — |
| `update` | Unavailable | Dropped | `--check` | — |
| `uninstall` | Unavailable | Dropped | — | — |
| `search diagnostic` | `search diagnostic --source SOURCE` | Ported or renamed | `--disease`, `--full` | — |
| `get diagnostic` | `get diagnostic ID --source SOURCE [SECTION]` | Ported or renamed | — | — |
| `gtr sync` | `sync gtr` | Ported or renamed | — | — |
| `who-ivd sync` | `sync who-ivd` | Ported or renamed | — | — |
| `search disease` | `search disease TEXT` or `search disease --source hpo --phenotype HP:ID` | Ported or renamed | `--query`, `--inheritance`, `--onset`, `--no-fallback` | — |
| `get disease` | `get disease ID [SECTION]` | Ported or renamed | `--name` | — |
| `disease drugs` | Unavailable | Dropped | `--limit`, `--offset` | — |
| `search drug` | `search drug TEXT --source SOURCE` | Ported or renamed | `--mechanism`, `--interactions`, `--product-type` | `--target`, `--type`, `--atc`, `--pharm-class` |
| `get drug` | `get drug ID [SECTION] --source SOURCE` | Ported or renamed | — | — |
| `drug interactions` | `get drug ID interactions --source ddinter` | Ported or renamed | — | — |
| `drug cell-lines` | Unavailable | Dropped | `--cell-line`, `--dataset`, `--limit`, `--offset` | — |
| `ema sync` | `sync ema` | Ported or renamed | — | — |
| `who sync` | `sync who-pq` | Ported or renamed | — | — |
| `ddinter sync` | `sync ddinter` | Ported or renamed | — | — |
| `cvx sync` | Unavailable | Dropped | — | — |
| `search gene` | `search gene TEXT --locus-group GROUP --band BAND` | Ported or renamed | `--query`, `--region`, `--pathway`, `--go` | — |
| `get gene` | `get gene SYMBOL [SECTION...]` | Ported or renamed | — | — |
| `gene definition` | `get gene SYMBOL` | Ported or renamed | — | — |
| `gene trials` | `search trial --gene SYMBOL` | Ported or renamed | — | — |
| `gene drugs` | Unavailable | Dropped | `--limit`, `--offset` | — |
| `gene articles` | `search article --gene SYMBOL` | Ported or renamed | — | — |
| `gene pathways` | `get gene SYMBOL pathways` or `search pathway --gene SYMBOL` | Ported or renamed | — | — |
| `gene cell-lines` | Unavailable | Deferred | — | `--group`, `--limit`, `--offset` |
| `search gwas` | `search gwas --gene SYMBOL` or `search gwas --trait TEXT` | Ported or renamed | — | — |
| `search pathway` | `search pathway TEXT`, `search pathway --gene SYMBOL` or `search pathway --top-level` | Ported or renamed | `--query`, `--type` | — |
| `get pathway` | `get pathway ID [SECTION]` | Ported or renamed | — | — |
| `pathway drugs` | Unavailable | Dropped | `--limit`, `--offset` | — |
| `pathway articles` | Unavailable | Dropped | `--limit`, `--offset` | — |
| `pathway trials` | Unavailable | Dropped | `--limit`, `--offset`, `--source` | — |
| `enrich` | Unavailable | Dropped | `--limit` | — |
| `search pgx` | `search pgx --source cpic --gene SYMBOL` or `search pgx --source clinpgx --variant RSID` | Ported or renamed | `--evidence` | `--pgx-testing` |
| `get pgx` | `get pgx --source cpic --gene SYMBOL [SECTION]` | Ported or renamed | `--full` | — |
| `search phenotype` | `search phenotype TEXT` | Ported or renamed | — | — |
| `search protein` | `search protein TEXT` or `search protein --gene SYMBOL` | Ported or renamed | `--all-species` | `--include-unreviewed`, `--disease`, `--existence` |
| `get protein` | `get protein ID [--section SECTION]` | Ported or renamed | — | — |
| `protein structures` | `protein structures ID` | Ported or renamed | — | — |
| `study list` | `search study` | Ported or renamed | — | — |
| `study download` | `sync cbioportal-studies` and `get study ID files` | Ported or renamed | `--list` | — |
| `study query` | Unavailable | Dropped | `--study`, `--gene`, `--type`, `--chart`, `--terminal`, `--output`, `--title`, `--theme`, `--palette`, `--cols`, `--rows`, `--width`, `--height`, `--scale`, `--mcp-inline` | — |
| `study top-mutated` | Unavailable | Dropped | `--study`, `--limit` | — |
| `study filter` | Unavailable | Dropped | `--study`, `--mutated`, `--amplified`, `--deleted`, `--expression-above`, `--expression-below`, `--cancer-type` | — |
| `study cohort` | Unavailable | Dropped | `--study`, `--gene` | — |
| `study survival` | Unavailable | Dropped | `--study`, `--gene`, `--endpoint`, `--chart`, `--terminal`, `--output`, `--title`, `--theme`, `--palette`, `--cols`, `--rows`, `--width`, `--height`, `--scale`, `--mcp-inline` | — |
| `study compare` | Unavailable | Dropped | `--study`, `--gene`, `--type`, `--target`, `--chart`, `--terminal`, `--output`, `--title`, `--theme`, `--palette`, `--cols`, `--rows`, `--width`, `--height`, `--scale`, `--mcp-inline` | — |
| `study co-occurrence` | Unavailable | Dropped | `--study`, `--genes`, `--chart`, `--terminal`, `--output`, `--title`, `--theme`, `--palette`, `--cols`, `--rows`, `--width`, `--height`, `--scale`, `--mcp-inline` | — |
| `search trial` | `search trial TEXT` or `search trial --variant CHANGE` | Ported or renamed | `--no-alias-expand`, `--prior-therapies`, `--progression-on`, `--line-of-therapy` | — |
| `get trial` | `get trial NCT [SECTION...]` | Ported or renamed | — | — |
| `batch` | `get ENTITY ID1 ID2 ... [SECTION...]` | Ported or renamed | `--mode`, `--pdf` | — |
| `variant trials` | `search trial --gene SYMBOL --variant CHANGE` | Ported or renamed | — | — |
| `disease trials` | `search trial --condition TEXT` | Ported or renamed | — | — |
| `drug trials` | `search trial --intervention NAME` | Ported or renamed | `--no-alias-expand` | — |
| `search variant` | `search variant --gene SYMBOL --protein CHANGE` or `search variant --region REGION --build BUILD` | Ported or renamed | — | `--significance`, `--missing`, `--max-frequency`, `--min-cadd`, `--consequence`, `--population`, `--revel-min`, `--gerp-min`, `--tumor-site`, `--impact`, `--lof`, `--therapy` |
| `get variant` | `get variant ID [SECTION...] --build BUILD` | Ported or renamed | — | — |
| `variant structure` | Unavailable | Deferred | — | — |
| `variant oncokb` | `get variant ID oncokb --build BUILD --tumor-type TEXT` | Ported or renamed | — | — |
| `variant erepo` | `variant assertions CAID --source erepo` | Ported or renamed | `--gene` | — |
| `variant normalize` | `variant normalize --source SERVICE --hgvs TEXT` | Ported or renamed | — | — |
| `gene cspec document` | Unavailable | Deferred | — | — |

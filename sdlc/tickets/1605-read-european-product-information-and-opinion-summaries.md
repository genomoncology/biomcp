# 1605 — Read European product information and opinion summaries

Status: OPEN.

## Outcome

An agent can read and search a medicine's European product information and the European Medicines Agency's opinion summary, by section, as it can a US label.

## Why

This was the largest gap in the 48-question run on 576182672. Five of the 14 choices the MCP-only setup left blank on Round 3 needed European Medicines Agency documents: `cepheus-daratumumab` (trial results in the EU label), `fda-aems-eu-signals` (two, EU warnings), `sonrotoclax-landscape` (the recommended indication) and `tgct-us-eu-precedent` (why an application was refused). Agents with a shell fetched the PDFs themselves.

## Starts from

- The EMA adapter, the code that reads FDA label PDFs, and ticket 1597, which is changing EMA fields and search at the same time.

## Decisions

- PM decision 2026-12-19: check EMA's reuse terms and crawl rules first and record them. If they do not allow this use, stop and report.
- Read the current English product information and, for a medicine with an opinion, its summary of opinion or refusal summary. Find each document from EMA's own data or medicine page, not from a guessed address.
- Product information uses EMA's section numbers (such as 4.4) and names, with the same `--find`, size limits and paging as US labels. Give the document's date or revision as stated, and its link.
- Read a document only when asked. Say clearly when none is published yet, when it cannot be read, and when a section is not found. These are three different answers.
- Never present the US label as a stand-in.

## Proof

- Cases for an authorised medicine by section and by `--find`, a positive opinion with no product information yet, a refusal, a withdrawn medicine, an unreadable document, and a source failure, over the command line, MCP and hosted mode.

## Defers

- Assessment reports, other languages, and the European Commission's Union Register.

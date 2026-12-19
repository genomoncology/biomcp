# 1605 — Read European product information and opinion summaries

Status: COMPLETE.
Landed: 891e6af00daab96bfcf1ec1162c456ae6655d828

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

## Reuse terms and crawl rules (checked 2026-12-19)

- `https://www.ema.europa.eu/robots.txt`: allows `/en/medicines/`, `/en/documents/`, and `/*/documents/report/*.json$`; disallows only Drupal admin/core/profiles/user/search/media/oembed/README paths; no `Crawl-delay`.
- `https://www.ema.europa.eu/en/about-us/about-website/legal-notice`: permits non-commercial and commercial reproduction and distribution in whole or in part with EMA acknowledged as source (third-party copyright excluded).
- `https://www.ema.europa.eu/en/about-us/about-website/download-website-data-json-data-format`: explicitly targets automated systems programmatically fetching documents or metadata.
- BioMCP retains the conservative local pacing ceiling (`1/1s`, concurrency `1`) and fetches medicine pages and PDFs only on demand.

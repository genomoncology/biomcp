# 1487 — Family M's regulatory sources get their public conversions

Status: COMPLETE.
Landed: 2b9dac0226fd10684a490f4b11edc8306e5b6d83

# Family M's regulatory sources get their public conversions

Status: OPEN.

## Outcome

Each of family M's remaining regulatory sources has a public conversion function that turns the source's raw reply or downloaded file into its BioData records without the fetch layer, with an arm in `biodata-convert-example` and a test against a saved reply we may republish or a synthetic one: Purple Book (`purple_book`), drug recalls (`fda_drug_recall`), safety communications (`fda_dsc`), safety signals (`fda_signals`), withdrawn accelerated approvals (`fda_withdrawals`) and WHO prequalification (`who_pq`).

## Why

The BioData move decision (`sdlc/decisions/2026-12-09-finish-the-biodata-move-for-1-0.md`) says each family adds one conversion per source. Ticket 1477 gave family L's drug sources (and Drugs@FDA and the WHO eEML) their conversions and split these out so each change stays reviewable: these sources are read with the fetch feature and are assembled across several reads (safety communications with their pages, Purple Book products from presentations, signals from an index and quarterly tables).

## Starts from

- Ticket 1477's conversions (`chembl::to_drug`, `drugsfda::to_approvals`, `ema::to_authorizations`, `ddinter::to_interactions` and the others), their no-fetch `#[path]` modules in the adapters' `lib.rs`, and `tests/drug_replies.rs` in `biodata-convert-example`.
- `crate::openfda::rows` for the openFDA recall reply; `biomcp_decode::table` for the file-based sources.
- Orange Book is not a separate source: Drugs@FDA's `reference_drug` product field carries it, and 1477's Drugs@FDA conversion keeps it.

## Keeps

- Reply JSON; every source pace, deadline and licence filter; builds with and without the fetch feature. Never use OncoKB or COSMIC data in fixtures. A value a publisher adds later is kept, never refused or dropped.

## Proof

- One conversion per listed source, each with an example arm and a test against a saved reply; the no-fetch build and lint; the conversion example tests; the fast check; the docs check.

## Report

- Branched from ticket 1477's reviewed tip and merged its accepted tip; it lands with 1477.
- Six conversions, each with an example arm and a test in `crates/biodata-convert-example/tests/drug_replies.rs`: `purple_book::to_presentations` (a monthly CSV), `fda_drug_recall::to_recalls` (an openFDA enforcement reply), `fda_dsc::to_communication` (FDA's index, the communication's ID and its page), `fda_signals::to_signals` (an index, the address it links for a quarter, and that quarter's table), `fda_withdrawals::to_withdrawals` (FDA's table page) and `who_pq::to_rows` (WHO's finished-product export).
- The two assembled sources take every read they are built from, as AlphaGenome's conversion takes its request. The example reads them as `fda-dsc PAGE INDEX ID` and `fda-safety-signals TABLE INDEX URL`; its other arms keep their arguments.
- Each conversion runs the mapping BioMCP's reads run, moved out of the fetch layer where needed: the DSC index and page readers, the FDA table reader, the signals table decoder and quarter labels, the withdrawals table (now `fda_withdrawals_table.rs`, so the existing module keeps its path), the Purple Book roster reader, the WHO row mapper and the drug recall mapper, whose declined-record problem now builds without fetch.
- Purple Book converts to presentations, the records its file states. Products are BioMCP's summary of the presentations a search matched, so they have no conversion of their own; `summarize` builds them.
- Unknown publisher values stay: a new licence type goes to `unlisted_license_type`, a new recall classification or status stays as published, and a WHO date in a new form keeps its text with status `unreadable`. Each has a synthetic case.
- A reply conversion keeps the good rows, as the live read does (the rule 1477's review set): a drug recall without a well-formed recall number is left out and the rest of its page kept, and only the first FDA table under the expected headings is read, a later one being what BioMCP names as a refused member. Downloaded files keep their whole-file refusal: a WHO export row with the wrong number of cells refuses the file (`convert::rows`), and a Purple Book file that is not a complete monthly report is refused, as BioMCP's import refuses it.
- A safety communications index whose table holds no rows is refused, as a live read refuses it, rather than read as listing no such communication (review fix).
- Reply JSON, paces, deadlines and licence filters are unchanged. No wrappers.txt or allow-list entries were added.
- Fixtures: FDA pages and openFDA replies already saved under `tests/replies` (public domain), the shipped Purple Book CSV, and synthetic WHO and signals replies. No OncoKB or COSMIC data.

# 1604 — Find FDA's complete response letters

Status: COMPLETE.
Landed: ec787ad5a6f337e5f0cae8709cf78a4eaf77240c

## Outcome

An agent can find and read FDA's published complete response letters by drug or application number.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- In case `tolebrutinib-ms-ops` four setups used curl to read openFDA's `transparency/crl.json`. The MCP-only agent could not confirm the date. `get drug tolebrutinib markets` says only that there is no US record.
- openFDA returns the NDA 219624 letter, dated 12/23/2025, with its full text. The file is dated 2026-12-18.

## Starts from

- The openFDA adapters and Drugs@FDA misses.

## Decisions

- PM update 2026-12-19: Ian confirmed there is no freeze date, so this ticket builds for 1.0 now (superseding the earlier 1.0.1 deferral).
- openFDA terms checked 2026-12-19 (`https://open.fda.gov/terms/`, `https://open.fda.gov/license/`, `https://open.fda.gov/apis/transparency/completeresponseletters/`): CC0 1.0 public domain dedication with standard openFDA third-party exceptions (`Use::Open`, shared `openfda::TERMS`).
- Search by drug name, company and application number, with or without the space openFDA stores. Link it from a Drugs@FDA miss. Say that FDA publishes only some letters.
- Leave out the company representative's name and address.

## Proof

- Cases for a drug with a letter, one without, an application number in both forms, and a letter too long for one reply.

## Defers

- None.

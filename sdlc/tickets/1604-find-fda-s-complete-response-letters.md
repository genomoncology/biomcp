# 1604 — Find FDA's complete response letters

Status: OPEN.

## Outcome

An agent can find and read FDA's published complete response letters by drug or application number.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- In case `tolebrutinib-ms-ops` four setups used curl to read openFDA's `transparency/crl.json`. The MCP-only agent could not confirm the date. `get drug tolebrutinib markets` says only that there is no US record.
- openFDA returns the NDA 219624 letter, dated 12/23/2025, with its full text. The file is dated 2026-12-18.

## Starts from

- The openFDA adapters and Drugs@FDA misses.

## Decisions

- PM decision 2026-12-19: this is a new source, so it is set for 1.0.1, after 1.0.
- Search by drug name, company and application number, with or without the space openFDA stores. Link it from a Drugs@FDA miss. Say that FDA publishes only some letters.
- Leave out the company representative's name and address.

## Proof

- Cases for a drug with a letter, one without, an application number in both forms, and a letter too long for one reply.

## Defers

- Set for 1.0.1.

# 1477 — Drug sources get their public conversions

Status: COMPLETE.
Landed: 6b7bb98a4ab9479faa7fd484084023b09d6ecfe7

## Outcome

Each drug source has a public conversion function that turns the source's raw reply into BioData records without the fetch layer, with an arm in `biodata-convert-example` and a test against a saved reply we may republish or a synthetic one: family L's ChEMBL, MyChem, openFDA label, Drugs@FDA, EMA, WHO eEML, DDInter and Open Targets, and family M's regulatory sources once ticket 1462 lands.

## Why

The BioData move decision (`sdlc/decisions/2026-12-09-finish-the-biodata-move-for-1-0.md`) says each family adds one conversion per source. Families L and M deferred theirs (question 867), ticket 1452 was widened to take them, and its developer and PM split them out here (question 1272) because they need their own module splits and design choice.

## Starts from

- The gene-section conversions of 1452 (`gnomad::to_constraint`, `clingen::to_validity`, `gencc::to_submissions` and the others), their no-fetch `#[path]` modules in the adapters' `lib.rs`, and the shared table reader `biomcp_decode::table`.
- Each drug module is fetch-only, and its mapping reads fetch-only helpers in `drug_sources` (name kinds, received dates, publisher terms). Those helpers that hold no fetch policy move out first, so a mapping can build without fetch.
- MyChem's card mapping keeps only the components the leg's licence policy allows (`drug_sources::components`). The conversion must keep that filter in force: it applies the same default component policy without a leg, never passing through a component BioMCP would leave out.

## Design choice

A drug card has no single BioData record: it is a `DrugIdentity`, its `DrugRecordDetails` and four `DrugIdentityRelation` lists (cross-references, parents, products, formulations). Either BioData gains a `DrugRecord` aggregate holding them, or each source gets one conversion per existing record. Recommended: the `DrugRecord` aggregate, built from the same mapped card BioMCP replies with, because a card's parts only make sense together (the relations name the identity they hang from) and one call per source keeps the example and tests to one arm each. Sources whose reply is not a card (Drugs@FDA approvals, EMA and WHO listings, DDInter interactions, Open Targets indications and targets) convert to their existing records.

## Keeps

- Reply JSON; every source pace, deadline and licence filter; builds with and without the fetch feature. Never use OncoKB or COSMIC data in fixtures.

## Proof

- One conversion per listed source, each with an example arm and a test against a saved reply; the no-fetch build and lint; the conversion example tests; the fast check; the docs check.

## Report

- Family M's regulatory conversions moved to ticket 1487, which starts from this branch. This ticket covers family L's eight sources.
- BioData gained `DrugRecord` (BioData ticket 0052). ChEMBL, MyChem and openFDA label convert to it through one helper, `drug_card::record`, which applies BioData's `DrugRecordDetails::partitioned`. Core's reply serializer calls the same function, so the name rule lives in BioData only.
- The other sources convert to their existing records: Drugs@FDA to each application's identity, products, newest submission, original approval and every submission with its listed documents; EMA to each medicine's identity, authorization event and date roles; WHO eEML to one listing; DDInter to interaction claims, with rows naming the same unordered pair merged; Open Targets to identity, indication claims and target relations.
- Orange Book has no conversion of its own: BioMCP reads it only as Drugs@FDA's `reference_drug` product field, which the Drugs@FDA conversion carries.
- MyChem's conversion reads only `mychem::DEFAULT_COMPONENTS`; a fetch-build test checks that list against the component declaration's default policy.
- EMA's conversion keeps veterinary rows, as the medicines file states them, and makes no referral decision. WHO eEML's listing leaves `alternative_to` empty, because that list comes from a second request.
- Drugs@FDA's conversion leaves out a product, submission or document row a live read refuses and keeps the rest of the application, as BioMCP's approvals rows keep it (review fix). A submission with no document list gives `None`, apart from an empty list.
- DDInter's conversion reads an empty cell as an absent value, as the partition download reads it (review fix).
- Fetch-only items are gated with `cfg(feature = "fetch")`; no dead-code expectation was added. `NumericDate` builds without fetch with only its day-first order.

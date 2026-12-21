# 1400 — biodata-reference-on-docs-site

Status: COMPLETE. Landed on main through ticket 1432 at ead6e69f3, per the PM decision of 2026-12-09. Publishing the site stays Ian's decision.

Milestone: 10

## Outcome

The docs site has a BioData section generated from BioData's checked-in schemas at the pinned revision, so it can't drift:

- One overview page: what BioData is, how BioMCP replies relate to it, and how to use the schemas and TypeScript types.
- One page per family (trial, drug, variant, gene, disease, article, adverse event, …), not one page per type. Each type on it shows its description and a table of fields: name, type (linked to that type's entry, on this page or another family's), required or optional, and description.
- A filter box on the BioData pages that jumps to any type or field by name as you type, from a small generated index, without a server.
- Site search indexes only the overview and one entry per family page (type names, not every field), so BioData doesn't flood search results for ordinary questions.

## Why

Ian, 2026-12-03: "I don't want to bloat the search engine with a bunch of stuff from BioData, but I also want to make the BioData section easy to navigate (so people understand what the classes are, what their fields are, what their types are, ... and the descriptions of them)." The site has no BioData section today.

## Proof

- Proof: the site build fails when a schema type has no page entry, when a type link doesn't resolve, or when the pinned BioData revision's schemas differ from what the pages were generated from.
- Proof: a search for a common word such as "status" returns no more than the family pages from BioData.
- Proof: `make site-build` and `make docs-check` through `pm job`.

## Changes

- Changes: site generator, BioData pages, filter index and script, search settings. Depends on BioData 0027 (schemas) and 0031 (descriptions); lands with the docs site (0401).

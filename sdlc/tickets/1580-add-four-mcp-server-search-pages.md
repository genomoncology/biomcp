# 1580 — Add four MCP server search pages

Status: COMPLETE.
Landed: 2f4de883f7b2bf2787afd128d193a4f7419be7ca

## Outcome

Four pages answer people who search for an MCP server for ClinicalTrials.gov, for openFDA and FAERS, for ClinVar and gnomAD, and for rare disease.

## Why

Only PubMed has such a page today (`answers/mcp-server-for-pubmed.mdx`). Ian approved making BioMCP easier to find on 2026-12-18.

## Starts from

- The PubMed page as the pattern, and the matching source and how-to pages.

## Decisions

- PM decision 2026-12-18: each page answers the question in its first two sentences, shows how to connect, gives one real question with its real reply from the built program, names what the source cannot tell you, and links the fuller guides. FAERS counts are reports, not rates or proof of cause. A trial listing is not eligibility advice.
- Claim only what the program does. Compare with no other product.

## Keeps

- One goal per page, checked examples and the site build checks.

## Proof

- The site build passes, every example was run, and each page is linked from `answers/index`.

## Defers

- Workflow guides, and anything published outside the site.

Depends on: 1573

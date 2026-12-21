# 1347 — name-source-confirmed-empty-lists

Status: COMPLETE.
Landed: d588eaf7209bb026c3653c35246420dda5493d41

Milestone: 10

## Outcome

When iCite returns a known paper with an empty citing list, HPO or Monarch returns a known phenotype with an empty requested section, or SEER returns an empty site catalog, the reply states what the source returned. The caller can tell a verified empty list from an unknown identifier, missing field or unread source.

## Evidence

- The recorded CLI transcript in j52164 identifies these cases. iCite returns the held PMID 30010954 with a null citing list. HPO returns empty synonym and xref arrays for the recorded terms. Monarch returns a held phenotype with its documented null xref form. The empty SEER catalog is distinct from a populated catalog with no matching site.
- Use the prior decisions on the iCite null list (ticket 1287) and phenotype sections (ticket 0929). State only what the named source establishes.

## Proof

- Proof: add an assertion to the existing complete-empty cases for each source showing the identified record or catalog and the scope of the empty answer. Pair with existing unknown-id, missing-field or unread-source controls. Show the new assertion fails with the old replies. Use the same shared reply representation across CLI and MCP.
- Keeps: the genuine complete-empty result, its counts, existing error statuses and actual source scope. Source-specific evidence belongs only on the affected path. Use an existing notice, hint, reason or equivalent machine-readable evidence field.

## Changes

- Changes: the iCite citation, phenotype section and SEER catalog result mappers, and their existing recorded cases. Ticket 1311 owns general case validation.

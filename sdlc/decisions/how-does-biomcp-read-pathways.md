# How does BioMCP read pathways?

**Answer:** Reactome is the default. WikiPathways is a second source, read from its own files. A pathway page follows the source's own paging and total, so it may hold fewer rows than asked for after the exact type check.

A gene row shows the source's reference, its HGNC ID when there is one, and how many contexts it has. The contexts are one layer deeper, so none is clipped.

A pathway's drugs, articles and trials are not offered. Each would fan out or match on titles, so the refusal names the direct search instead.

**Why:** The PM's rulings, October 26, 2026. Showing every context made the first page about three times its size allowance.

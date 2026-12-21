# How does BioMCP search genome-wide association studies?

**Answer:** Through the GWAS Catalog's own service, with no local copy, in the Catalog's order by p-value, smallest first.

- A p-value threshold is exact, and an equal value qualifies. Because rows arrive in order, BioMCP reads until the first row above it, and gives a qualifying total only when it reached the end. There is no other sort.
- Combined selectors use the Catalog's own "and".
- `--trait` matches the Catalog's trait label, not the wording a paper reported, and help says so.
- Child traits and the wider gene set are off unless asked for, and each needs its own selector.

**Why:** The PM's rulings, October 26, 2026. 0.9 intersected two 50-row lists itself and could miss a match.

# How does BioMCP find and read a variant?

**Answer:** `get variant` takes a published identifier: an rsID, a ClinGen CAid, a ClinVar ID or HGVS with its reference sequence. HGVS on a chromosome, such as `chr7:g.`, needs `--build`; plain coordinates such as `7-140753336-A-T` mean GRCh38 without one. It also takes a gene and protein change such as BRAF V600E, or a name ClinVar files for its own record, such as CFTR F508del.

- **Every candidate comes back,** each with how it was selected. BioMCP never takes the first.
- **Notation goes to the source as checked text,** and the source resolves it. The ClinGen Allele Registry is the default, and the caller may choose Mutalyzer or VariantValidator. BioMCP has no notation parser of its own beyond a small protein-change parse, and never repairs a spelling: it shows the paper's input beside the service's rejection.
- **The card is compact.** Every other source is a named section that calls only its own source.
- **Recurrence needs a named cohort:** an explicit cBioPortal study, profile and sample set, with its terms. There is no default cohort and no inferred denominator.
- **A filter ships only with a known-positive case** checked against the source's own query.

Not offered: mapping a variant onto a protein structure, and ClinGen's criteria documents, until a real question needs one.

**Why:** Ian reported on November 17, 2026, that BRAF V600E was refused, so `get` takes it now. The rest are the PM's rulings, October 24, 2026, under [no guessing from text](does-biomcp-guess-meaning-from-text.md).

**Reopen if:** Someone wants a full notation parser. That needs a new ruling.

# Which PDFs does BioMCP read?

**Answer:** Only documents that regulators and trial registries publish: FDA's approval and safety documents, EMA's product documents and ClinicalTrials.gov's trial documents. One pure-Rust reader takes out the text, with limits on pages, text and memory, in a separate process.

It never reads a journal's PDF. It reports the open link, status and license, and downloads the file when asked, so the caller can use a PDF tool of their choice. Full text of papers comes from PMC's open-access set and Europe PMC preprints. Supplementary PDFs are linked, not read.

A download goes only to a public host checked on every redirect, sends no credential, follows at most three redirects, stops at 25 MB, and must be a real PDF. If a company proxy applies to that host, it is refused with a reason.

**Why:** Ian, October 24, 2026: turning a paper's PDF into text is a hard problem other tools solve. Of four papers tried, one open link gave a PDF. Regulatory documents have no other machine-readable form, so the reader came back for them on November 4, 2026.

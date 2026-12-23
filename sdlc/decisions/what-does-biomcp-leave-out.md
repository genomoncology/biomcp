# Which kinds of work does BioMCP leave out?

**Answer:** BioMCP covers search and get for every entity. A get may return a study and a paper's supplementary files. It leaves out:

- **Study calculations and charts.** It gives each cBioPortal study and the counts cBioPortal itself reports, not mutation rankings, co-occurrence, cohort splits, survival or comparisons computed over downloaded files.
- **Gene-set enrichment** through g:Profiler. An agent can call g:Profiler itself.
- **Benchmarks.** BioASQ and other question sets are evaluation inputs, not product.
- **Direct COSMIC access.** The only COSMIC data shown is the old pre-license copy inside MyVariant.info.
- **FHIR and OMOP.** They are promised for no version, and no website page or release note mentions them.

FDA drug and device recalls, and NCI organizations and biomarkers, are in.

**Why:** Ian, October 23 to 25, 2026: BioMCP is entity-driven access to sources, not an analysis tool. He added recalls and the NCI searches on October 28 ("I'm good with both", of drug and device recalls), because agents already used them. On FHIR, December 20: "Take out fhir."

**Reopen if:** Ian asks for one of these by name.

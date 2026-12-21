---
name: biomcp-research
description: Use BioMCP to plan multi-step evidence lookups for treatments, clinical trial recruitment or sites, drug labels and pharmacogenomics, variant pathogenicity and normalization, gene and disease relationships, phenotypes, pathways, and literature follow-up. Choose a worked example for the calls to make and the evidence to check before answering.
---

# BioMCP research workflows

Open the worked example that matches the question. Use the skill manifest or `resources/list` to see which references this server serves.

Signs: `search phenotype TEXT` gives HPO IDs. `search disease --source hpo --phenotype HP:… --phenotype HP:…` lists diseases annotated with all IDs, with genes.

| Question | Reference |
| --- | --- |
| Find evidence for a treatment in a molecular setting | [Treatment lookup](references/01-treatment-lookup.md) |
| Connect a symptom to phenotypes and diseases | [Symptom to phenotype](references/02-symptom-phenotype.md) |
| Orient a gene and disease investigation | [Gene–disease orientation](references/03-gene-disease-orientation.md) |
| Follow up on an article and its citations | [Article follow-up](references/04-article-follow-up.md) |
| Check a variant's pathogenicity assertions | [Variant pathogenicity](references/05-variant-pathogenicity.md) |
| Find a drug label and regulatory record | [Drug regulatory evidence](references/06-drug-regulatory.md) |
| Find protein functions, locations and domains | [Gene function and localization](references/07-gene-function-localization.md) |
| Trace a mechanism through a pathway | [Mechanism and pathway](references/08-mechanism-pathway.md) |
| Screen recruiting trials for a variant | [Trial recruitment](references/09-trial-recruitment.md) |
| Assemble pharmacogenomic evidence for a gene | [Pharmacogene evidence](references/10-pharmacogene-cumulative.md) |
| Find genes at a disease-associated locus | [Disease locus mapping](references/11-disease-locus-mapping.md) |
| Trace which genes regulate a cellular process | [Cellular process regulation](references/12-cellular-process-regulation.md) |
| Find cataloged mutations at a coordinate | [Mutation catalog](references/13-mutation-catalog.md) |
| Disambiguate a gene name | [Syndrome disambiguation](references/14-syndrome-disambiguation.md) |
| Interpret a source that returns no record | [Negative evidence](references/15-negative-evidence.md) |
| Normalize a variant to comparable identifiers | [Variant normalization](references/16-normalize-to-codes.md) |
| Find literature for an exact protein change | [Exact variant literature](references/17-exact-variant-literature.md) |
| Locate nearby trial sites | [Nearby trial sites](references/18-trial-sites-nearby.md) |

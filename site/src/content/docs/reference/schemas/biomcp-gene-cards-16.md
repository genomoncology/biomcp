---
title: Reply of biomcp get gene (biomcp.gene-cards/16)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get gene: the fields
  of schema biomcp.gene-cards/16."
goal: "Parse the biomcp.gene-cards/16 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.gene-cards/16
kind: reference
verified: 2026-12-19
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get gene`](/reference/commands/get-gene/) replies with `schema` set to `biomcp.gene-cards/16`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.gene-cards/16` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_GeneCards](#reply_genecards). `query` holds [Reply_GeneGet](#reply_geneget). `query` repeats the request as BioMCP read it.

### Reply_GeneCards

Gene answers in input order.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_GeneItem](#reply_geneitem) | Requested inputs and their answers. Optional. |

### Reply_GeneGet

Get one to twenty human gene inputs in their original order.

| Field | Type | Meaning |
| --- | --- | --- |
| `constraint_release` | [Reply_ConstraintRelease](#reply_constraintrelease) | Choose a gnomAD release for MANE Select. Optional. |
| `input` | list of [Reply_GeneInput](/reference/schemas/types/#reply_geneinput) | Gene symbols or checked identifiers, in input order. |
| `section` | list of [Reply_GeneSectionWord](#reply_genesectionword) | Requested [section words](/concepts/progressive-disclosure/), preserving caller order and repetitions.<br />Trailing section words select sections. Use --section WORD to keep inputs that equal a section word as inputs.<br />A later word near a section name, or naming another record's section, is refused; give such an ID first or use --section. Optional. |
| `section_only` | boolean | Keep resolved identity and constraint rows. Use with the constraint section. Optional. |

### Other types in this reply

41 more types appear only in this reply: [Reply_AccessionBase](#reply_accessionbase), [Reply_CancerPtpm](#reply_cancerptpm), [Reply_Capped_PathwayRef](#reply_capped_pathwayref), [Reply_CivicGene](#reply_civicgene), [Reply_ClinGenActionability](#reply_clingenactionability), [Reply_ClinGenActionabilityContext](#reply_clingenactionabilitycontext), [Reply_ClinGenActionabilityPair](#reply_clingenactionabilitypair), [Reply_ClinGenActionabilityRow](#reply_clingenactionabilityrow), [Reply_ClinGenGene](#reply_clingengene), [Reply_ClinGenGeneDosage](#reply_clingengenedosage), [Reply_ClinVarGeneCounts](#reply_clinvargenecounts), [Reply_ClinVarGermlineCounts](#reply_clinvargermlinecounts), [Reply_ClinVarReviewCounts](#reply_clinvarreviewcounts), [Reply_Constraint](#reply_constraint), [Reply_ConstraintRelease](#reply_constraintrelease), [Reply_ExpectedCount](#reply_expectedcount), [Reply_GenccGene](#reply_genccgene), [Reply_GeneExpression](#reply_geneexpression), [Reply_GeneItem](#reply_geneitem), [Reply_GeneSection](#reply_genesection), [Reply_GeneSectionWord](#reply_genesectionword), [Reply_GeneSections](#reply_genesections), [Reply_Oncokb](#reply_oncokb), [Reply_OncokbCard](#reply_oncokbcard), [Reply_OncokbGeneType](#reply_oncokbgenetype), [Reply_OncokbTranscript](#reply_oncokbtranscript), [Reply_PathwayRef](#reply_pathwayref), [Reply_Protein_UniProtAcc](#reply_protein_uniprotacc), [Reply_RnaAbundance](#reply_rnaabundance), [Reply_RnaUnit](#reply_rnaunit), [Reply_Section_Array_of_Protein_UniProtAcc](#reply_section_array_of_protein_uniprotacc), [Reply_Section_Capped_PathwayRef](#reply_section_capped_pathwayref), [Reply_Section_CivicGene](#reply_section_civicgene), [Reply_Section_ClinGenGene](#reply_section_clingengene), [Reply_Section_ClinVarGeneCounts](#reply_section_clinvargenecounts), [Reply_Section_Constraint](#reply_section_constraint), [Reply_Section_GenccGene](#reply_section_genccgene), [Reply_Section_GeneExpression](#reply_section_geneexpression), [Reply_Section_Oncokb](#reply_section_oncokb), [Reply_TissueNtpm](#reply_tissuentpm), [Reply_WithUnit_RnaAbundance_RnaUnit](#reply_withunit_rnaabundance_rnaunit). Open the list below to read their fields.

<details>
<summary>Fields of the 41 other types</summary>

### Reply_AccessionBase

An accession whose source states no version; never used for an allele location.

Type: string.

### Reply_CancerPtpm

One cancer's RNA abundance from the Human Protein Atlas, in protein-coding transcripts per million.

| Field | Type | Meaning |
| --- | --- | --- |
| `ptpm` | [Reply_WithUnit_RnaAbundance_RnaUnit](#reply_withunit_rnaabundance_rnaunit) | Finite nonnegative abundance in pTPM. |
| `tissue` | [Reply_Text](/reference/schemas/types/#reply_text) | Cancer tissue name exactly as the atlas gives it. |

### Reply_Capped_PathwayRef

A list cut to a maximum length. `total` counts the items before the cut.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_PathwayRef](#reply_pathwayref) | The items, in the source's order. Optional. |
| `total` | integer (uint64) | How many distinct items there were before the cut. |

### Reply_CivicGene

CIViC's gene-level entry, without its evidence or variant lists.

| Field | Type | Meaning |
| --- | --- | --- |
| `description` | [Reply_Text](/reference/schemas/types/#reply_text) or null | CIViC's whole gene description, absent when CIViC has none. Optional. |
| `id` | [Reply_SourceIdentifier_uint64](/reference/schemas/types/#reply_sourceidentifier_uint64) | CIViC feature identifier of the gene. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Link to the gene's CIViC page. Optional. |
| `variant_count` | integer or null | Number of curated variants CIViC reports for the gene. Optional. |

### Reply_ClinGenActionability

ClinGen's independent adult and pediatric summaries.

| Field | Type | Meaning |
| --- | --- | --- |
| `adult` | [Reply_ClinGenActionabilityContext](#reply_clingenactionabilitycontext) | Adult working group summary. |
| `pediatric` | [Reply_ClinGenActionabilityContext](#reply_clingenactionabilitycontext) | Pediatric working group summary. |
| `report_index` | [Reply_Text](/reference/schemas/types/#reply_text) | Publisher's index of clinical actionability reports. |

### Reply_ClinGenActionabilityContext

Result of looking up one gene in one actionability summary.

| Field | Type | Meaning |
| --- | --- | --- |
| `curations` | list of [Reply_ClinGenActionabilityRow](#reply_clingenactionabilityrow) | Matching rows in publisher order. Optional. |
| `status` | [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | Read outcome and matching row count when available. |

### Reply_ClinGenActionabilityPair

A published outcome-intervention pair and its working group scores.

| Field | Type | Meaning |
| --- | --- | --- |
| `effectiveness` | [Reply_Text](/reference/schemas/types/#reply_text) | Effectiveness score and evidence grade as published. |
| `intervention` | [Reply_Text](/reference/schemas/types/#reply_text) | Intervention the working group scored for that outcome. |
| `likelihood` | [Reply_Text](/reference/schemas/types/#reply_text) | Likelihood score and evidence grade as published. |
| `nature_of_intervention` | [Reply_Text](/reference/schemas/types/#reply_text) | Score for how burdensome or risky the intervention is, as published. |
| `outcome` | [Reply_Text](/reference/schemas/types/#reply_text) | Health outcome the working group scored. |
| `overall` | [Reply_Text](/reference/schemas/types/#reply_text) | Total score and evidence grades as published. |
| `severity` | [Reply_Text](/reference/schemas/types/#reply_text) | Severity score as published. |

### Reply_ClinGenActionabilityRow

One gene-condition row from a ClinGen actionability score summary.

| Field | Type | Meaning |
| --- | --- | --- |
| `disease` | [Reply_Text](/reference/schemas/types/#reply_text) | Condition named by the working group, in its own words. |
| `early_rule_out` | [Reply_Text](/reference/schemas/types/#reply_text) | Published status of the early rule-out stage. |
| `pair` | [Reply_ClinGenActionabilityPair](#reply_clingenactionabilitypair) or null | The outcome and intervention, when the working group scored one. Optional. |
| `report_url` | [Reply_Text](/reference/schemas/types/#reply_text) | Link to the working group's evidence summary report. |
| `status` | [Reply_Text](/reference/schemas/types/#reply_text) | Curation status as published, including retractions. |

### Reply_ClinGenGene

ClinGen gene validity, dosage and actionability in published source order.

| Field | Type | Meaning |
| --- | --- | --- |
| `actionability` | [Reply_ClinGenActionability](#reply_clingenactionability) or null | Clinical actionability summaries for single-gene requests. Optional. |
| `dosage_date` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Date ClinGen gives for the dosage assessment, spelled as ClinGen spells it. Optional. |
| `dosage_evidence_status` | [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) or null | Outcome of reading the detailed gene dosage file, when the gene has an NCBI ID. Optional. |
| `dosage_status` | [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | Outcome of the dosage sensitivity source read. |
| `haploinsufficiency` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Haploinsufficiency (copy loss) assessment in ClinGen's words, when a dosage row exists. Optional. |
| `haploinsufficiency_evidence` | [Reply_ClinGenGeneDosage](#reply_clingengenedosage) or null | Published copy-loss score and the papers supporting it. Optional. |
| `triplosensitivity` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Triplosensitivity (copy gain) assessment in ClinGen's words, when a dosage row exists. Optional. |
| `triplosensitivity_evidence` | [Reply_ClinGenGeneDosage](#reply_clingengenedosage) or null | Published copy-gain score and the papers supporting it. Optional. |
| `validity` | list of [Reply_ClinGenValidity](/reference/schemas/types/#reply_clingenvalidity) | Whole gene–disease validity records in file order. Optional. |
| `validity_status` | [Reply_SourceOutcome](/reference/schemas/types/#reply_sourceoutcome) | Outcome of the gene–disease validity source read. |

### Reply_ClinGenGeneDosage

Evidence from ClinGen's detailed gene dosage file for one direction, copy loss or gain.

| Field | Type | Meaning |
| --- | --- | --- |
| `pmids` | list of [Reply_Pmid](/reference/schemas/types/#reply_pmid) | PubMed identifiers of the supporting papers, in ClinGen's order. Optional. |
| `score` | integer or null | Dosage score ClinGen published, when evaluated; zero means no evidence. Optional. |

### Reply_ClinVarGeneCounts

ClinVar variation records (VCV) that list this gene, each counted once whatever its assemblies. Records that also list other genes are included; somatic classifications are not counted.

| Field | Type | Meaning |
| --- | --- | --- |
| `build` | [Reply_Text](/reference/schemas/types/#reply_text) | ClinVar database build that answered, as E-utilities einfo names it. |
| `build_updated` | [Reply_Text](/reference/schemas/types/#reply_text) | ClinVar's last update of that build, in its own spelling. |
| `germline` | [Reply_ClinVarGermlineCounts](#reply_clinvargermlinecounts) | Records by the classification terms in their aggregate germline label. |
| `pathogenic_or_likely` | integer (uint64) | Pathogenic, likely pathogenic and pathogenic/likely pathogenic records together. |
| `pathogenic_or_likely_grch38` | integer (uint64) | Of those, records with a GRCh38 position; the rest are placed only on GRCh37 or not at all. |
| `pathogenic_or_likely_review` | [Reply_ClinVarReviewCounts](#reply_clinvarreviewcounts) | Pathogenic or likely pathogenic records by their germline review status; the buckets do not overlap. |
| `records` | integer (uint64) | Variation records that list this gene. |
| `scope` | [Reply_Text](/reference/schemas/types/#reply_text) | What the counts cover, in plain words. |
| `term` | [Reply_Text](/reference/schemas/types/#reply_text) | ClinVar search term behind `records`; the other counts add classification and review filters. |

### Reply_ClinVarGermlineCounts

Germline classification counts by the terms in each record's aggregate label. ClinVar joins a label's terms with `/` and `;`, as in "Pathogenic/Likely pathogenic; risk factor", and each record counts in the bucket of the classification terms its label lists. "Pathogenic, low penetrance" and "VUS-high" are terms of their own. The buckets do not overlap, except for the rare label that lists terms from two of them, such as "Uncertain significance; Pathogenic/Likely pathogenic".

| Field | Type | Meaning |
| --- | --- | --- |
| `benign` | integer (uint64) | Records whose label includes Benign and not Likely benign. |
| `benign_likely_benign` | integer (uint64) | Records whose label includes both Benign and Likely benign. |
| `conflicting` | integer (uint64) | Records whose label includes Conflicting classifications of pathogenicity, such as<br />"Conflicting classifications of pathogenicity; risk factor". |
| `likely_benign` | integer (uint64) | Records whose label includes Likely benign and not Benign. |
| `likely_pathogenic` | integer (uint64) | Records whose label includes Likely pathogenic and not Pathogenic, such as "Likely<br />pathogenic/Pathogenic, low penetrance". |
| `other` | integer (uint64) | Records whose label includes none of the terms above: no germline classification, not<br />provided, risk factor alone, "Pathogenic, low penetrance" alone, a bare VUS-high or VUS-mid,<br />and other terms. |
| `pathogenic` | integer (uint64) | Records whose label includes Pathogenic and not Likely pathogenic, such as "Pathogenic; risk<br />factor" and "Pathogenic/Pathogenic, low penetrance". |
| `pathogenic_likely_pathogenic` | integer (uint64) | Records whose label includes both Pathogenic and Likely pathogenic, such as<br />"Pathogenic/Likely pathogenic/Pathogenic, low penetrance; risk factor". |
| `uncertain_significance` | integer (uint64) | Records whose label includes Uncertain significance, such as "Uncertain<br />significance/VUS-high". |

### Reply_ClinVarReviewCounts

Disjoint germline review status counts.

| Field | Type | Meaning |
| --- | --- | --- |
| `expert_panel` | integer (uint64) | Reviewed by expert panel (three stars). |
| `multiple_submitters` | integer (uint64) | Criteria provided, multiple submitters, no conflicts (two stars). |
| `no_assertion_criteria` | integer (uint64) | No assertion criteria provided (no stars). |
| `other` | integer (uint64) | Records whose review status ClinVar's search did not place in one of the above. |
| `practice_guideline` | integer (uint64) | Practice guideline (four stars). |
| `single_submitter` | integer (uint64) | Criteria provided, single submitter (one star). |

### Reply_Constraint

gnomAD's gene constraint metrics for its preferred transcript of the gene.

| Field | Type | Meaning |
| --- | --- | --- |
| `exp_lof` | [Reply_ExpectedCount](#reply_expectedcount) or null | Expected number of loss-of-function variants gnomAD reports for this transcript. Optional. |
| `flags` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Quality flags gnomAD sets on the metrics, omitted when it sets none. Optional. |
| `loeuf` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Upper confidence bound of the observed-to-expected loss-of-function ratio (LOEUF). Optional. |
| `mis_z` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Missense Z score. Optional. |
| `obs_lof` | integer or null | Number of loss-of-function variants gnomAD observed for this transcript. Optional. |
| `oe_lof` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Observed-to-expected loss-of-function ratio. Optional. |
| `pli` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Probability of loss-of-function intolerance (pLI). Optional. |
| `syn_z` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Synonymous Z score. Optional. |
| `transcript` | [Reply_AccessionBase](#reply_accessionbase) | gnomAD's MANE Select transcript for the gene, otherwise its canonical transcript. |
| `version` | [Reply_Text](/reference/schemas/types/#reply_text) | gnomAD dataset family for the default read, or the exact release of a chosen table. |

### Reply_ConstraintRelease

gnomAD releases with supported constraint tables.

| Value | Meaning |
| --- | --- |
| `v4.0` | Version 4.0 table. |
| `v4.1` | Version 4.1 table. |

### Reply_ExpectedCount

A finite, nonnegative expected count that may include a fractional part.

Type: number (double).

### Reply_GenccGene

GenCC records in published order without merged classifications.

| Field | Type | Meaning |
| --- | --- | --- |
| `submissions` | list of [Reply_GenccSubmission](/reference/schemas/types/#reply_genccsubmission) | Individual submissions in source order. |

### Reply_GeneExpression

A gene's Human Protein Atlas expression and subcellular location annotations.

| Field | Type | Meaning |
| --- | --- | --- |
| `rna_cancer_ptpm` | list of [Reply_CancerPtpm](#reply_cancerptpm) | Abundance in each cancer the atlas lists for this gene, in pTPM. Optional. |
| `rna_cancer_specificity` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The atlas's RNA cancer specificity category. Optional. |
| `rna_tissue_distribution` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The atlas's RNA tissue distribution category, such as "Detected in many". Optional. |
| `rna_tissue_ntpm` | list of [Reply_TissueNtpm](#reply_tissuentpm) | Abundance in each tissue the atlas lists for this gene, in nTPM. Optional. |
| `rna_tissue_specificity` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The atlas's RNA tissue specificity category, such as "Tissue enhanced". Optional. |
| `subcellular_additional` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Additional subcellular locations the atlas assigns to the protein. Optional. |
| `subcellular_main` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Main subcellular locations the atlas assigns to the protein. Optional. |

### Reply_GeneItem

Answer to one requested input.

| Field | Type | Meaning |
| --- | --- | --- |
| `answer` | [Reply_GeneResolution](/reference/schemas/types/#reply_generesolution) or null | Absent only when identity lookup failed. Optional. |
| `input` | [Reply_GeneInput](/reference/schemas/types/#reply_geneinput) | Original checked input. |
| `more` | list of [Reply_GeneSection](#reply_genesection) | Applicable sections left out of this request. Optional. |
| `oncokb` | [Reply_OncokbCard](#reply_oncokbcard) or null | Verified keyed source card annotation. Optional. |
| `sections` | [Reply_GeneSections](#reply_genesections) or null | Requested sections, present only for a resolved identity. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | This input's outcome. |

### Reply_GeneSection

A landed section that can be requested for a gene.

Type: string.

### Reply_GeneSectionWord

A section request word, including expansion to all landed sections.

Type: string.

### Reply_GeneSections

Landed gene sections, each retaining its source and explicit state.

| Field | Type | Meaning |
| --- | --- | --- |
| `civic` | [Reply_Section_CivicGene](#reply_section_civicgene) or null | CIViC gene-level curation. Optional. |
| `clingen` | [Reply_Section_ClinGenGene](#reply_section_clingengene) or null | ClinGen validity and dosage assessments. Optional. |
| `clinvar` | [Reply_Section_ClinVarGeneCounts](#reply_section_clinvargenecounts) or null | ClinVar germline classification and review status counts. Optional. |
| `constraint` | [Reply_Section_Constraint](#reply_section_constraint) or null | Population constraint reported by gnomAD. Optional. |
| `expression` | [Reply_Section_GeneExpression](#reply_section_geneexpression) or null | Human Protein Atlas expression annotations. Optional. |
| `gencc` | [Reply_Section_GenccGene](#reply_section_genccgene) or null | GenCC assessments, retained separately for each submitter. Optional. |
| `oncokb` | [Reply_Section_Oncokb](#reply_section_oncokb) or null | Keyed source gene details. Optional. |
| `pathways` | [Reply_Section_Capped_PathwayRef](#reply_section_capped_pathwayref) or null | Lowest-level human Reactome mappings. Optional. |
| `protein` | [Reply_Section_Array_of_Protein_UniProtAcc](#reply_section_array_of_protein_uniprotacc) or null | Reviewed human UniProt proteins linked to this gene. Optional. |

### Reply_Oncokb

OncoKB's whole gene summary and background, and its transcript on each build.

| Field | Type | Meaning |
| --- | --- | --- |
| `background` | [Reply_Text](/reference/schemas/types/#reply_text) or null | OncoKB's whole gene background prose. Optional. |
| `grch37` | [Reply_OncokbTranscript](#reply_oncokbtranscript) | Transcripts OncoKB names on GRCh37. |
| `grch38` | [Reply_OncokbTranscript](#reply_oncokbtranscript) | Transcripts OncoKB names on GRCh38. |
| `summary` | [Reply_Text](/reference/schemas/types/#reply_text) or null | OncoKB's whole gene summary. Optional. |
| `version` | [Reply_Text](/reference/schemas/types/#reply_text) or null | OncoKB data release the text comes from, when the release was confirmed. Optional. |

### Reply_OncokbCard

OncoKB's short gene annotation: its gene type and highest levels.

| Field | Type | Meaning |
| --- | --- | --- |
| `gene_type` | [Reply_SourceText](/reference/schemas/types/#reply_sourcetext) or null | OncoKB's gene classification in its own spelling, including one it adds later. Optional. |
| `gene_type_code` | [Reply_OncokbGeneType](#reply_oncokbgenetype) or null | Coded classification, given only for the five spellings OncoKB publishes today. Optional. |
| `highest_resistance_level` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Highest resistance level OncoKB states for the gene, such as LEVEL_R1. Optional. |
| `highest_sensitive_level` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Highest therapeutic sensitivity level OncoKB states for the gene, such as LEVEL_1. Optional. |
| `version` | [Reply_Text](/reference/schemas/types/#reply_text) or null | OncoKB data release the annotation comes from, when the release was confirmed. Optional. |

### Reply_OncokbGeneType

OncoKB's stated gene classification.

Type: string.

### Reply_OncokbTranscript

The transcript OncoKB uses for a gene on one genome build.

| Field | Type | Meaning |
| --- | --- | --- |
| `isoform` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Ensembl isoform OncoKB names, kept apart from HGNC's MANE transcript. Optional. |
| `refseq` | [Reply_Text](/reference/schemas/types/#reply_text) or null | RefSeq transcript OncoKB names. Optional. |

### Reply_PathwayRef

A pathway reference without membership or hierarchy data.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_ReactomeId](/reference/schemas/types/#reply_reactomeid) | Human stable identifier. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Whole source pathway name. Optional. |

### Reply_Protein_UniProtAcc

A reviewed human protein listed by the authoritative gene record.

| Field | Type | Meaning |
| --- | --- | --- |
| `accession` | [Reply_UniProtAcc](/reference/schemas/types/#reply_uniprotacc) | Checked primary accession. |
| `function` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Whole source function paragraphs, omitted when absent. Optional. |
| `length` | integer or null | Sequence length in amino acids. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Recommended protein name. Optional. |
| `subcellular_locations` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Source subcellular location names. Optional. |

### Reply_RnaAbundance

A finite nonnegative RNA abundance expressed in the field's stated unit.

Type: number (double).

### Reply_RnaUnit

RNA abundance units the Human Protein Atlas publishes.

Values: `nTPM`, `pTPM`.

### Reply_Section_Array_of_Protein_UniProtAcc

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` (list of [Reply_Protein_UniProtAcc](#reply_protein_uniprotacc)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_Capped_PathwayRef

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_Capped_PathwayRef](#reply_capped_pathwayref)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_CivicGene

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_CivicGene](#reply_civicgene)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ClinGenGene

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ClinGenGene](#reply_clingengene)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ClinVarGeneCounts

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ClinVarGeneCounts](#reply_clinvargenecounts)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_Constraint

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_Constraint](#reply_constraint)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_GenccGene

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_GenccGene](#reply_genccgene)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_GeneExpression

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_GeneExpression](#reply_geneexpression)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_Oncokb

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_Oncokb](#reply_oncokb)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_TissueNtpm

One tissue's RNA abundance from the Human Protein Atlas, in normalized transcripts per million.

| Field | Type | Meaning |
| --- | --- | --- |
| `ntpm` | [Reply_WithUnit_RnaAbundance_RnaUnit](#reply_withunit_rnaabundance_rnaunit) | Finite nonnegative abundance in nTPM. |
| `tissue` | [Reply_Text](/reference/schemas/types/#reply_text) | Tissue name exactly as the atlas gives it. |

### Reply_WithUnit_RnaAbundance_RnaUnit

A source number with its explicitly stated unit; missing units stay absent.

| Field | Type | Meaning |
| --- | --- | --- |
| `unit` | [Reply_RnaUnit](#reply_rnaunit) or null | Publisher unit or code, without conversion or inference. Optional. |
| `value` | [Reply_RnaAbundance](#reply_rnaabundance) | Unchanged numeric source value. |

</details>

## Next

[`biomcp get gene`](/reference/commands/get-gene/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

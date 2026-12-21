---
title: Reply of biomcp get protein (biomcp.protein-card/14)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get protein: the
  fields of schema biomcp.protein-card/14."
goal: "Parse the biomcp.protein-card/14 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.protein-card/14
kind: reference
verified: 2026-12-19
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get protein`](/reference/commands/get-protein/) replies with `schema` set to `biomcp.protein-card/14`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.protein-card/14` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_ProteinCard](#reply_proteincard). `query` holds [Reply_ProteinGet](/reference/schemas/types/#reply_proteinget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_ProteinCard

Answers to requested inputs; ambiguous gene inputs retain all candidates.

| Field | Type | Meaning |
| --- | --- | --- |
| `coordinate_note` | string or null | How to read feature and domain spans; present when any section holds one. Optional. |
| `items` | list of [Reply_ProteinCardItem](#reply_proteincarditem) | One result per input in caller order. Optional. |

### Other types in this reply

24 more types appear only in this reply: [Reply_InteractionEvidence](#reply_interactionevidence), [Reply_ProteinCardItem](#reply_proteincarditem), [Reply_ProteinChembl](#reply_proteinchembl), [Reply_ProteinChemblMechanism](#reply_proteinchemblmechanism), [Reply_ProteinChemblMechanisms](#reply_proteinchemblmechanisms), [Reply_ProteinChemblTarget](#reply_proteinchembltarget), [Reply_ProteinDisease](#reply_proteindisease), [Reply_ProteinDiseaseComment](#reply_proteindiseasecomment), [Reply_ProteinDiseaseNote](#reply_proteindiseasenote), [Reply_ProteinDiseasesResult](#reply_proteindiseasesresult), [Reply_ProteinEvidence](#reply_proteinevidence), [Reply_ProteinFeaturePage](#reply_proteinfeaturepage), [Reply_ProteinInteraction](#reply_proteininteraction), [Reply_ProteinInteractions](#reply_proteininteractions), [Reply_ProteinSections](#reply_proteinsections), [Reply_Section_ProteinChembl](#reply_section_proteinchembl), [Reply_Section_ProteinChemblMechanisms](#reply_section_proteinchemblmechanisms), [Reply_Section_ProteinComplexes](#reply_section_proteincomplexes), [Reply_Section_ProteinDiseasesResult](#reply_section_proteindiseasesresult), [Reply_Section_ProteinDomains](#reply_section_proteindomains), [Reply_Section_ProteinFeaturePage](#reply_section_proteinfeaturepage), [Reply_Section_ProteinFunctionResult](#reply_section_proteinfunctionresult), [Reply_Section_ProteinInteractions](#reply_section_proteininteractions), [Reply_Section_ProteinSequenceResult](#reply_section_proteinsequenceresult). Open the list below to read their fields.

<details>
<summary>Fields of the 24 other types</summary>

### Reply_InteractionEvidence

STRING evidence channel scores (0 to 1); zero channels are omitted.

| Field | Type | Meaning |
| --- | --- | --- |
| `coexpression` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Score from co-expression across samples. Optional. |
| `cooccurrence` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Score from phylogenetic co-occurrence across genomes. Optional. |
| `databases` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Score from curated pathway and complex databases. Optional. |
| `experiments` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Score from experimental and biochemical data. Optional. |
| `fusion` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Score from gene fusion events. Optional. |
| `neighborhood` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Score from conserved gene neighborhood on the genome. Optional. |
| `textmining` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) or null | Score from co-mention in the literature. Optional. |

### Reply_ProteinCardItem

One requested identity and its source outcome, without first-hit selection.

| Field | Type | Meaning |
| --- | --- | --- |
| `audit` | [Reply_ProteinAudit](/reference/schemas/types/#reply_proteinaudit) or null | [Native](/concepts/glossary/#native) audit for the selected entry only. Optional. |
| `candidates` | list of [Reply_ProteinHeader](/reference/schemas/types/#reply_proteinheader) | Competing exact source identities when a gene does not resolve uniquely. Optional. |
| `header` | [Reply_ProteinHeader](/reference/schemas/types/#reply_proteinheader) or null | Exact resolved native header; absent for ambiguity or failure. Optional. |
| `input` | [Reply_ProteinInput](/reference/schemas/types/#reply_proteininput) | Original caller identity. |
| `more` | list of [Reply_ProteinSection](/reference/schemas/types/#reply_proteinsection) | Supported sections not requested. Optional. |
| `sections` | [Reply_ProteinSections](#reply_proteinsections) or null | Requested bounded sections only. Optional. |
| `status` | [Reply_Status](/reference/schemas/types/#reply_status) | Outcome of this input. |

### Reply_ProteinChembl

ChEMBL's human single-protein targets for one UniProt accession, with ChEMBL's own totals and curated drug mechanisms.

| Field | Type | Meaning |
| --- | --- | --- |
| `accession` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The UniProt accession ChEMBL was asked about: an isoform's canonical accession, since<br />ChEMBL names canonical accessions. Optional. |
| `items` | list of [Reply_ProteinChemblTarget](#reply_proteinchembltarget) | The targets, each with its assay and activity totals. Optional. |
| `mechanisms` | [Reply_Section_ProteinChemblMechanisms](#reply_section_proteinchemblmechanisms) or null | Curated drug mechanisms ChEMBL lists for the targets above; a target with no curated<br />mechanism reports `state: "data"` and `total: 0`, distinct from a failed read (`state: "unavailable"`). Optional. |
| `organism` | [Reply_Text](/reference/schemas/types/#reply_text) or null | ChEMBL organism filter applied when finding and counting targets, such as `Homo sapiens`. Optional. |
| `target_type` | [Reply_Text](/reference/schemas/types/#reply_text) or null | ChEMBL target type filter applied when finding and counting targets, such as `SINGLE PROTEIN`. Optional. |
| `total` | integer (uint64) | Human single-protein targets ChEMBL lists for the accession; the count to report. Optional. |

### Reply_ProteinChemblMechanism

One curated drug mechanism ChEMBL lists for a protein target.

| Field | Type | Meaning |
| --- | --- | --- |
| `action_type` | [Reply_Text](/reference/schemas/types/#reply_text) or null | ChEMBL action type (such as `INHIBITOR`, `ANTAGONIST`, `AGONIST`), when stated. Optional. |
| `drug` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Preferred drug name from ChEMBL when published. Optional. |
| `max_phase` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Highest clinical development phase ChEMBL states on the mechanism (`max_phase`), when stated. Optional. |
| `mechanism` | [Reply_Text](/reference/schemas/types/#reply_text) or null | ChEMBL mechanism-of-action wording, when stated. Optional. |
| `molecule_chembl_id` | [Reply_DrugId](/reference/schemas/types/#reply_drugid) | ChEMBL molecule ID of the drug (such as `CHEMBL1171829`). |
| `target_chembl_id` | [Reply_Text](/reference/schemas/types/#reply_text) | ChEMBL target ID this mechanism acts on (such as `CHEMBL2337`). |

### Reply_ProteinChemblMechanisms

Curated drug mechanisms ChEMBL lists for a protein's single-protein targets, with the whole-set count first.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_ProteinChemblMechanism](#reply_proteinchemblmechanism) | Bounded mechanism rows for this page. Optional. |
| `offset` | integer (uint32) | Zero-based row offset of this page within the mechanisms collection. Optional. |
| `total` | integer (uint64) | Curated mechanism rows ChEMBL lists for the protein's single-protein targets; the count to report. Optional. |

### Reply_ProteinChemblTarget

One ChEMBL single-protein target; its totals are ChEMBL's own counts, not rows a consumer read.

| Field | Type | Meaning |
| --- | --- | --- |
| `activity_count` | integer (uint64) | Activity records ChEMBL lists for this target. |
| `assay_count` | integer (uint64) | Assays ChEMBL lists for this target. |
| `id` | [Reply_Text](/reference/schemas/types/#reply_text) | ChEMBL target ID, such as CHEMBL3105. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | ChEMBL preferred target name. Optional. |
| `organism` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Species of the target as ChEMBL names it, such as Homo sapiens. Optional. |

### Reply_ProteinDisease

A disease named in a UniProt comment.

| Field | Type | Meaning |
| --- | --- | --- |
| `acronym` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Short form UniProt gives for this disease. Optional. |
| `description` | [Reply_Text](/reference/schemas/types/#reply_text) or null | UniProt's description of the condition. Optional. |
| `evidence` | list of [Reply_ProteinEvidence](#reply_proteinevidence) | Evidence attached directly to the structured disease. Optional. |
| `id` | [Reply_Text](/reference/schemas/types/#reply_text) or null | UniProt disease accession, such as DI-00001. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) | Disease name given in UniProt's diseaseId field. |
| `xref` | [Reply_SourceIdentifier_Text](/reference/schemas/types/#reply_sourceidentifier_text) or null | External database and identifier attached to the disease. Optional. |

### Reply_ProteinDiseaseComment

A UniProt disease comment containing a named disease, one or more notes, or both.

| Field | Type | Meaning |
| --- | --- | --- |
| `disease` | [Reply_ProteinDisease](#reply_proteindisease) or null | Structured condition when UniProt names one. Optional. |
| `molecule` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Protein or isoform label that scopes the whole comment. Optional. |
| `notes` | list of [Reply_ProteinDiseaseNote](#reply_proteindiseasenote) | Statements in publisher order, each with its own evidence. Optional. |

### Reply_ProteinDiseaseNote

One note in a UniProt disease comment.

| Field | Type | Meaning |
| --- | --- | --- |
| `evidence` | list of [Reply_ProteinEvidence](#reply_proteinevidence) | Evidence attached to this note alone. Optional. |
| `text` | [Reply_Text](/reference/schemas/types/#reply_text) | Complete wording of this note. |

### Reply_ProteinDiseasesResult

Whole source UniProt disease comments and their own evidence.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_ProteinDiseaseComment](#reply_proteindiseasecomment) | Native disease comments in source order, including note-only comments without a disease accession. Optional. |
| `total` | integer (uint64) | Disease comments in the whole section, all of them shown; the count to report. Optional. |

### Reply_ProteinEvidence

One UniProt evidence code with its optional source reference.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Evidence and Conclusion Ontology identifier supplied by UniProt. |
| `id` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Identifier of the cited record in that source. Optional. |
| `source` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Database or publication index cited for the evidence. Optional. |

### Reply_ProteinFeaturePage

First page of features embedded in the selected protein card.

| Field | Type | Meaning |
| --- | --- | --- |
| `attribution` | [Reply_Attribution](/reference/schemas/types/#reply_attribution) | Entry provenance shared by the section's features. |
| `items` | list of [Reply_ProteinFeatureRow](/reference/schemas/types/#reply_proteinfeaturerow) | Rows in source order. |
| `total` | integer (uint64) | Native feature count before the section limit. |

### Reply_ProteinInteraction

One STRING functional association; a score is STRING's confidence (0 to 1), not a measured affinity.

| Field | Type | Meaning |
| --- | --- | --- |
| `evidence` | [Reply_InteractionEvidence](#reply_interactionevidence) | Channel scores that are above zero; an absent channel scored zero. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) | STRING preferred name of the partner, usually its gene symbol. |
| `score` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) | STRING combined confidence from all evidence channels, from 0 to 1. |
| `string_id` | [Reply_Text](/reference/schemas/types/#reply_text) | Partner STRING protein identity, such as 9606.ENSP00000269305. |

### Reply_ProteinInteractions

STRING interaction partners of one protein, strongest combined score first.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_ProteinInteraction](#reply_proteininteraction) | Bounded first rows in STRING's order, highest combined score first. Optional. |
| `min_score` | number (double) | The lowest combined score kept: STRING's medium confidence, 0.4. |
| `string_id` | [Reply_Text](/reference/schemas/types/#reply_text) | STRING entry the asked accession maps to. STRING keeps one protein per gene, so distinct<br />products of one gene, such as CDKN2A's P42771 and Q8N726, share one entry and one partner list. |
| `total` | integer (uint64) | Partners at or above `min_score` in the whole STRING list; the count to report. Optional. |
| `version` | [Reply_Text](/reference/schemas/types/#reply_text) | STRING release that scored these partners. |

### Reply_ProteinSections

Independent source section states; all discloses bounded first pages only.

| Field | Type | Meaning |
| --- | --- | --- |
| `chembl` | [Reply_Section_ProteinChembl](#reply_section_proteinchembl) or null | Requested ChEMBL human single-protein targets, totals and curated drug mechanisms. Optional. |
| `complexes` | [Reply_Section_ProteinComplexes](#reply_section_proteincomplexes) or null | Requested exact participant-admitted header page. Optional. |
| `diseases` | [Reply_Section_ProteinDiseasesResult](#reply_section_proteindiseasesresult) or null | Requested UniProt disease notes and structured disease comments. Optional. |
| `domains` | [Reply_Section_ProteinDomains](#reply_section_proteindomains) or null | Requested InterPro match page. Optional. |
| `features` | [Reply_Section_ProteinFeaturePage](#reply_section_proteinfeaturepage) or null | Requested UniProt feature page. Optional. |
| `function` | [Reply_Section_ProteinFunctionResult](#reply_section_proteinfunctionresult) or null | Requested whole native function text and evidence. Optional. |
| `interactions` | [Reply_Section_ProteinInteractions](#reply_section_proteininteractions) or null | Requested STRING interaction partners, strongest first. Optional. |
| `isoforms` | [Reply_Section_ProteinSectionPage](/reference/schemas/types/#reply_section_proteinsectionpage) of [Reply_ProteinSectionPage](/reference/schemas/types/#reply_proteinsectionpage) of [Reply_ProteinIsoform](/reference/schemas/types/#reply_proteinisoform) or null | Requested native alternative-product page. Optional. |
| `sequence` | [Reply_Section_ProteinSequenceResult](#reply_section_proteinsequenceresult) or null | Requested direct sequence; absent/unavailable states remain explicit. Optional. |
| `structures` | [Reply_Section_ProteinSectionPage](/reference/schemas/types/#reply_section_proteinsectionpage) of [Reply_ProteinSectionPage](/reference/schemas/types/#reply_proteinsectionpage) of [Reply_ProteinStructureRef](/reference/schemas/types/#reply_proteinstructureref) or null | Requested structure-link page. Optional. |

### Reply_Section_ProteinChembl

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ProteinChembl](#reply_proteinchembl)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ProteinChemblMechanisms

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ProteinChemblMechanisms](#reply_proteinchemblmechanisms)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ProteinComplexes

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ProteinComplexes](/reference/schemas/types/#reply_proteincomplexes)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ProteinDiseasesResult

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ProteinDiseasesResult](#reply_proteindiseasesresult)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ProteinDomains

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ProteinDomains](/reference/schemas/types/#reply_proteindomains)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ProteinFeaturePage

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ProteinFeaturePage](#reply_proteinfeaturepage)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ProteinFunctionResult

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ProteinFunctionResult](/reference/schemas/types/#reply_proteinfunctionresult)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ProteinInteractions

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ProteinInteractions](#reply_proteininteractions)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

### Reply_Section_ProteinSequenceResult

One section of a record. `state` says whether the source returned data (`data`), answered with nothing (`empty`), failed (`unavailable`), was turned off (`skipped`), or the section does not apply to this record.

One of these forms:

- `state` is `"data"`: The source returned data for the section. Fields: `data` ([Reply_ProteinSequenceResult](/reference/schemas/types/#reply_proteinsequenceresult)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"empty"`: The source answered, with no data for this section. Fields: `record` ([Reply_SourceRecord](/reference/schemas/types/#reply_sourcerecord) or null, optional), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"unavailable"`: The source failed to answer. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"skipped"`: Your settings turned the source off, or a key it needs is missing, so BioMCP did not ask it. Fields: `reason` ([Reply_Reason](/reference/schemas/types/#reply_reason)), `source` ([Reply_Source](/reference/schemas/types/#reply_source)).
- `state` is `"not-applicable"`: The section does not apply to this record.

</details>

## Next

[`biomcp get protein`](/reference/commands/get-protein/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

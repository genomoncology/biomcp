---
title: Embedded worked examples
head:
  - tag: title
    content: Biomedical research workflows for AI agents | BioMCP
description: Worked examples for treatment evidence, trial recruitment, variant
  pathogenicity, pharmacogenomics and more, each with its first command.
goal: Find an embedded example for a question.
reader: An agent builder or researcher
kind: reference
verified: 2026-12-21
---

Run the command in the Read column to see each workflow and how to read its reply. Each one is a starting point for a kind of question, not a complete answer. The [agent skill](/getting-started/mcp-clients/agent-skill/) carries the same examples.

| Workflow | Read | First command |
| --- | --- | --- |
| Find published evidence for a treatment question | `biomcp skill 01-treatment-lookup` | `biomcp search article 'KRAS G12C sotorasib' --since 2024 --sort date --limit 5` |
| Look up a stated symptom term | `biomcp skill 02-symptom-phenotype` | `biomcp search phenotype headache --source monarch` |
| Read gene–disease source assessments | `biomcp skill 03-gene-disease-orientation` | `biomcp get gene MLH1 MSH2 MSH6 PMS2 EPCAM clingen` |
| Follow an article through its sources | `biomcp skill 04-article-follow-up` | `biomcp get article 33123537` |
| Inspect [native](/concepts/glossary/#native) variant assertions | `biomcp skill 05-variant-pathogenicity` | `biomcp variant assertions clinvar:13961 --source clinvar` |
| Read an exact regulatory medicine record | `biomcp skill 06-drug-regulatory` | `biomcp get drug EMEA/H/C/000406 --source ema` |
| Inspect protein features after gene resolution | `biomcp skill 07-gene-function-localization` | `biomcp get protein EGFR` |
| Read an identified pathway record | `biomcp skill 08-mechanism-pathway` | `biomcp search pathway 'Signaling by EGFR'` |
| Screen registry records in explicit stages | `biomcp skill 09-trial-recruitment` | `biomcp search trial --gene KIT --variant L576P --condition 'gastrointestinal stromal tumor' --limit 100 --exact-term` |
| Read separate pharmacogenomics tables | `biomcp skill 10-pharmacogene-cumulative` | `biomcp search pgx --gene DPYD --source cpic` |
| Find genes in a stated cytoband | `biomcp skill 11-disease-locus-mapping` | `biomcp search gene --band 9p21.3` |
| Inspect pathway membership and events | `biomcp skill 12-cellular-process-regulation` | `biomcp pathway genes R-HSA-5673001` |
| Inspect candidates at an explicit genomic position | `biomcp skill 13-mutation-catalog` | `biomcp search variant --region chr7:55259515-55259515 --build GRCh37 --limit 2` |
| Resolve an ambiguous gene name before disease review | `biomcp skill 14-syndrome-disambiguation` | `biomcp get gene p16` |
| Distinguish empty from unavailable source sections | `biomcp skill 15-negative-evidence` | `biomcp get gene MIR21 expression` |
| Keep normalization services independent | `biomcp skill 16-normalize-to-codes` | `biomcp variant normalize --source mutalyzer --hgvs 'NM_004333.4:c.1799T>A'` |
| Search literature with an explicit variant term | `biomcp skill 17-exact-variant-literature` | `biomcp search article 'AKT1 E17K'` |
| List a trial's nearest sites with only the columns needed | `biomcp skill 18-trial-sites-nearby` | `biomcp get trial NCT00627419 locations --lat 39.96 --lon -83.00 --limit 20 --fields=facility,city,state,status,distance_mi` |

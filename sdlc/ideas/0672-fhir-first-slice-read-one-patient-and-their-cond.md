# Read clinical records: FHIR and OMOP

Status: open.

Kind: idea
When: promised for no version (Ian, 2026-12-20: "Take out fhir")

## Problem

Ian's direction of October 29, 2026: BioMCP becomes the data and control plane for precision-medicine context for agents. It would reach FHIR servers and OMOP databases through adapters that turn their replies into BioData values, with no ORM and no hand-written API client. No public page or release note mentions this.

## First slice

Read one patient and their conditions from one FHIR server, read-only, and follow typed links into BioMCP genes, variants, trials and drugs. From Ian's note of October 27, 2026:

- Patient data never enters fixtures, logs, caches or Git. Tests use Synthea, the MIMIC-IV FHIR demo and HL7's examples.
- Hosted HTTP refuses patient reads, and sign-in keys stay in the environment.
- Each vendor's quirks are recorded in one place, with their source.

## What we know

- BioData types only the small values: time with precision, decimal, unit, quantity, coded value, identifier, record key, source and loss. Record shapes, adapters and query logic live in BioMCP, because FHIR R4 to R6 and OMOP 5.3 to 5.4 all stay live. Two experiments found that shared clinical records fail across backends.
- FHIR: search and get a patient with sections; search observations, conditions, medications and encounters; get a report. Each is planned from the server's capability statement with fixed fallbacks. A sync fills an offline store through bulk export.
- OMOP: concept search and hierarchy, concept sets, person search and profile, Phenotype Library cohorts, counts and attrition, characteristics, incidence and data quality, running OHDSI's declarative artifacts in Rust, with OHDSI's tools only as reference answers in tests.
- No released 0.9 version reads FHIR.

## Open questions

- Cohort counts break the promise that [BioMCP computes no statistics](../decisions/what-does-biomcp-leave-out.md).
- Real databases need a minimum cell count. OHDSI's default is 5.
- Does linking a FHIR library count as running another tool?

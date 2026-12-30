//! Checked source replies mapped into shared human gene values.
#[macro_use]
mod feature;

/// Public conversions from saved source replies to BioData records.
mod convert;
pub use convert::ConvertError;
pub mod article_rights;
/// Drug card helpers that hold no fetch policy.
mod drug_card;
mod mapped;
mod native_positions;
pub use native_positions::NativePositions;
pub mod pubmed;
mod raw;
pub use mapped::{Mapped, Refusal};
/// ClinicalTrials.gov native search.
pub mod ctgov;
/// FAERS publisher declaration.
pub mod faers;
/// Human Protein Atlas expression.
pub mod hpa;
pub mod jats;
/// MAUDE publisher declaration.
pub mod maude;
pub mod mydisease;
mod native_text;
#[cfg(test)]
mod native_text_tests;
/// Explicit keyed NCI native trials.
pub mod nci;
#[cfg(feature = "fetch")]
pub mod ndc;
pub mod ols;
mod openfda;
pub mod orphadata;
pub mod registry;
mod source_date;
mod source_text;
#[cfg(feature = "fetch")]
mod text_parts;
mod xml_element;

/// Restricted AlphaGenome prediction service; without the fetch layer, only its conversion.
pub mod alphagenome;
#[cfg(feature = "fetch")]
mod bundle_mapping;
#[cfg(feature = "fetch")]
pub mod civic;
/// Without the fetch layer, CIViC holds only the molecular-profile conversion.
#[cfg(not(feature = "fetch"))]
#[path = "civic/conversions.rs"]
pub mod civic;
#[cfg(feature = "fetch")]
pub mod clingen;
/// Without the fetch layer, ClinGen holds only the validity and dosage summary conversions.
#[cfg(not(feature = "fetch"))]
#[path = "clingen/conversions.rs"]
pub mod clingen;
#[cfg(feature = "fetch")]
pub mod complex_portal;
#[cfg(feature = "fetch")]
mod curation;
/// gnomAD constraint and short-variant population counts.
pub mod gnomad;
#[cfg(feature = "fetch")]
pub mod hgnc;
/// Without the fetch layer, HGNC holds only the withdrawn-symbols conversion.
#[cfg(not(feature = "fetch"))]
#[path = "hgnc/conversions.rs"]
pub mod hgnc;
#[cfg(feature = "fetch")]
/// Direct HPO publisher policy.
pub mod hpo;
/// Without the fetch layer, HPO holds only the term conversion.
#[cfg(not(feature = "fetch"))]
#[path = "hpo/conversions.rs"]
pub mod hpo;
#[cfg(feature = "fetch")]
pub mod interpro;
#[cfg(feature = "fetch")]
pub mod mygene;
#[cfg(feature = "fetch")]
/// Keyed OncoKB gene annotations.
pub mod oncokb;
/// Without the fetch layer, OncoKB holds only the variant annotation conversion.
#[cfg(not(feature = "fetch"))]
#[path = "oncokb/conversions.rs"]
pub mod oncokb;
#[cfg(feature = "fetch")]
mod quota_policy;
#[cfg(feature = "fetch")]
pub mod quotas;
pub mod reactome;
mod strict_input;
pub mod string_db;
#[cfg(feature = "fetch")]
pub mod uniprot;
#[cfg(feature = "fetch")]
pub mod wikipathways;
/// Without the fetch layer, WikiPathways holds only the catalog conversion.
#[cfg(not(feature = "fetch"))]
#[path = "wikipathways/conversions.rs"]
pub mod wikipathways;
#[cfg(feature = "fetch")]
pub use curation::{CurationLookup, CurationMatches};
#[cfg(feature = "fetch")]
pub mod allele_registry;
mod assertion;
/// Explicit cohort sample observations.
pub mod cbioportal;
pub mod chembl;
pub mod clinvar;
#[cfg(feature = "fetch")]
pub mod dailymed;
#[cfg(feature = "fetch")]
/// NCBI dbSNP merge history.
pub mod dbsnp;
#[cfg(feature = "fetch")]
pub mod ddinter;
/// Without the fetch layer, DDInter holds only the partition file conversion.
#[cfg(not(feature = "fetch"))]
#[path = "ddinter/conversions.rs"]
pub mod ddinter;
#[cfg(feature = "fetch")]
/// Disease publisher policy and pre-request component admission.
pub mod disease_sources;
#[cfg(feature = "fetch")]
/// Drug publisher declarations and independently labeled aggregator fields.
pub mod drug_sources;
#[cfg(feature = "fetch")]
pub mod drugsfda;
/// Without the fetch layer, Drugs@FDA holds only the approvals conversion.
#[cfg(not(feature = "fetch"))]
#[path = "drugsfda/conversions.rs"]
pub mod drugsfda;
#[cfg(feature = "fetch")]
/// EMA medicines bundle, fetched on first read and refreshed by explicit synchronization.
pub mod ema;
/// Without the fetch layer, EMA holds only the medicines file conversion.
#[cfg(not(feature = "fetch"))]
#[path = "ema/conversions.rs"]
pub mod ema;
pub mod erepo;
#[cfg(feature = "fetch")]
pub mod europepmc;
#[cfg(feature = "fetch")]
pub mod gencc;
/// Without the fetch layer, GenCC holds only the submissions conversion.
#[cfg(not(feature = "fetch"))]
#[path = "gencc/conversions.rs"]
pub mod gencc;
#[cfg(feature = "fetch")]
pub mod guidance;
/// GWAS Catalog v2 exact rsID associations.
pub mod gwas;
/// Cancer Hotspots residue counts.
pub mod hotspots;
pub mod icite;
#[cfg(feature = "fetch")]
/// Authenticated checks of the registered source credentials.
pub mod key_check;
/// Sentence resemblance in native provider order.
pub mod litsense;
/// Exact variant publication lookup.
pub mod litvar;
#[cfg(feature = "fetch")]
pub mod monarch;
/// Without the fetch layer, Monarch holds only the phenotype match conversion.
#[cfg(not(feature = "fetch"))]
#[path = "monarch/conversions.rs"]
pub mod monarch;
#[cfg(feature = "fetch")]
pub mod mutalyzer;
#[cfg(feature = "fetch")]
/// MyChem literal native candidate and document identity adapter.
pub mod mychem;
/// Without the fetch layer, MyChem holds only the drug record conversion.
#[cfg(not(feature = "fetch"))]
#[path = "mychem/conversions.rs"]
pub mod mychem;
/// MyVariant exact source identities and carried component facts.
pub mod myvariant;
/// NIH RePORTER research project grants.
pub mod nih_reporter;
#[cfg(feature = "fetch")]
pub mod openfda_label;
/// Without the fetch layer, openFDA labels hold only the drug record conversion.
#[cfg(not(feature = "fetch"))]
#[path = "openfda_label/conversions.rs"]
pub mod openfda_label;
#[cfg(feature = "fetch")]
pub mod opentargets;
/// Without the fetch layer, Open Targets holds only its drug mapping and conversion.
#[cfg(not(feature = "fetch"))]
#[path = "opentargets/conversions.rs"]
pub mod opentargets;
#[cfg(feature = "fetch")]
/// Exact public ORCID person and whole works records.
pub mod orcid;
#[cfg(feature = "fetch")]
/// Semantic Scholar graph metadata under one shared optional-key quota.
pub mod pdf;
pub mod pmc_oa;
pub mod pubtator;
mod received;
pub mod seer;
pub mod semantic_scholar;
#[cfg(feature = "fetch")]
pub mod sheet;
#[cfg(feature = "fetch")]
pub mod variantvalidator;
pub use received::received_date;
#[cfg(feature = "fetch")]
/// Adverse event publisher declarations and component admission.
pub mod adverse_event_sources;
/// Literal Cellosaurus discovery and exact cell identity.
pub mod cellosaurus;
#[cfg(feature = "fetch")]
/// ClinPGx publisher policy.
pub mod clinpgx;
#[cfg(feature = "fetch")]
/// CPIC publisher policy.
pub mod cpic;
/// Exact native FDA clearance retrieval.
pub mod fda_510k;
/// FDA companion table publisher policy.
pub mod fda_cdx;
#[cfg(feature = "fetch")]
pub mod fda_crl;
#[cfg(not(feature = "fetch"))]
#[path = "fda_crl/conversions.rs"]
pub mod fda_crl;
/// Native medical device recall records and exact enforcement classification.
pub mod fda_device_recall;
#[cfg(feature = "fetch")]
pub mod fda_drug_recall;
#[cfg(not(feature = "fetch"))]
#[path = "fda_drug_recall/conversions.rs"]
pub mod fda_drug_recall;
#[cfg(feature = "fetch")]
pub mod fda_dsc;
#[cfg(not(feature = "fetch"))]
#[path = "fda_dsc/conversions.rs"]
pub mod fda_dsc;
mod fda_html;
/// openFDA PMA publisher policy.
pub mod fda_pma;
#[cfg(feature = "fetch")]
pub mod fda_signals;
#[cfg(not(feature = "fetch"))]
#[path = "fda_signals/conversions.rs"]
pub mod fda_signals;
#[cfg(feature = "fetch")]
pub mod fda_withdrawals;
#[cfg(not(feature = "fetch"))]
#[path = "fda_withdrawals_table.rs"]
pub mod fda_withdrawals;
#[cfg(feature = "fetch")]
mod fda_withdrawals_table;
/// Diagnostic publisher declarations; command dispatch is not yet implemented.
pub mod gtr;
fetch! {
    mod native_window;
    #[cfg(test)]
    mod native_window_tests;
    mod openfda_key;
    /// Shared pharmacogenomics publisher policy.
    pub mod pgx_sources;
    /// WHO export publisher policy.
    pub mod who_ivd;
    pub use native_window::{NativeWindow, native_page_short};
    pub use openfda::NamePageError;
    /// Adapter-owned source and bundle declarations.
    pub mod decl;
    mod device_search;
}
/// GraphQL alias batches; without the fetch layer only their reply reader.
mod graphql;
#[cfg(feature = "fetch")]
pub mod purple_book;
#[cfg(not(feature = "fetch"))]
#[path = "purple_book/conversions.rs"]
pub mod purple_book;
/// Explicit CDC WONDER vaccine report summaries.
pub mod vaers;
#[cfg(feature = "fetch")]
/// WHO Model List of Essential Medicines listings from the WHO eEML.
pub mod who_eml;
/// Without the fetch layer, the WHO eEML holds only the listing conversion.
#[cfg(not(feature = "fetch"))]
#[path = "who_eml/conversions.rs"]
pub mod who_eml;
#[cfg(feature = "fetch")]
/// WHO finished pharmaceutical product prequalification.
pub mod who_pq;
#[cfg(not(feature = "fetch"))]
#[path = "who_pq/conversions.rs"]
pub mod who_pq;

//! Resolve checked human gene inputs through authoritative source adapters.
pub mod article;
mod count_text;
mod gene;
pub mod store;

mod context;
mod next;
mod obsolete;
mod openfda_text;
mod pdf_find;
/// Help and reply guidance for source record types.
pub mod route_scope;
mod run;
mod status;
mod text_find;
pub use context::{
    CLI_DRUG_BATCH_BYTES, CLI_TRIAL_BATCH_BYTES, Ctx, DRUG_BATCH_BYTES, DRUG_NAME_LIMIT,
    DRUG_NAME_LOOKUP, FIT_DEADLINE, LABEL_BYTES, MAX_DRUG_BATCH_BYTES, MAX_LABEL_BYTES,
    MAX_TRIAL_BATCH_BYTES, MIN_DRUG_BATCH_BYTES, MIN_TRIAL_BATCH_BYTES, TRIAL_BATCH_BYTES,
};
pub use run::{Action, Bundle, TrialArmProjection, run, run_drug_parts, run_with_arm_projection};
pub use status::{Outcome, batch_status_deferred, status as batch_status, sync_status};

mod fan_out;

pub mod health;
pub mod pdf_child;

pub mod trial;
mod variant;

mod disease;
/// Single-source drug discovery and exact native cards.
mod drug;

/// Source-owned adverse event search.
mod adverse_event;

/// Source-owned diagnostic laboratory tests and relations.
mod diagnostic;
/// Explicit CPIC gene and native context retrieval.
mod pgx;

/// Explicit native device report cards and sections.
mod adverse_event_maude;

mod biomarker;
mod grant;
mod nci_search;
mod organization;
/// Native human pathway discovery and exact cards.
mod pathway;
/// Literal phenotype discovery and exact independent source cards.
mod phenotype;
mod publish;
mod source_snapshot;
/// Stored study catalog discovery.
mod study;

/// Exact reviewed-human protein discovery and cards.
mod protein;

/// Checked native GWAS association search.
mod gwas;

/// Provider-local author discovery and exact cards.
mod author;
/// Literal Cellosaurus discovery and exact cell identity.
mod cell_line;

mod prepare;

/// Source facts used by command interfaces.
pub mod sources;

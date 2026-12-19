//! The adapter crate's integration tests, built as one program; mapped_refusals keeps its own trial runner (1454).
#[path = "alphagenome_registration.rs"]
mod alphagenome_registration;
#[path = "batch_bounds.rs"]
mod batch_bounds;
#[path = "ctgov_refusals.rs"]
mod ctgov_refusals;
#[path = "custom_refusals.rs"]
mod custom_refusals;
#[path = "deferred_keys_tests.rs"]
mod deferred_keys_tests;
#[path = "fda_crl_text.rs"]
mod fda_crl_text;
#[path = "pdf_maps.rs"]
mod pdf_maps;
#[path = "pdf_reader.rs"]
mod pdf_reader;
#[path = "pdf_structure.rs"]
mod pdf_structure;
#[path = "pmc_body.rs"]
mod pmc_body;
#[path = "pmc_limits.rs"]
mod pmc_limits;
#[path = "protein_storage.rs"]
mod protein_storage;
#[path = "score_variant.rs"]
mod score_variant;
#[path = "source_declarations.rs"]
mod source_declarations;
#[path = "tensors.rs"]
mod tensors;

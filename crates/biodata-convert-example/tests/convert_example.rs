//! The conversion example's integration tests, built as one program (1454).
// The shared reader loads once; each module imports it, since one file may not load twice.
#[path = "article_replies.rs"]
mod article_replies;
#[path = "drug_replies.rs"]
mod drug_replies;
#[path = "gene_replies.rs"]
mod gene_replies;
#[path = "phenotype_replies.rs"]
mod phenotype_replies;
#[path = "safety_communication_replies.rs"]
mod safety_communication_replies;
#[path = "saved_replies.rs"]
mod saved_replies;
mod support;
#[path = "variant_replies.rs"]
mod variant_replies;

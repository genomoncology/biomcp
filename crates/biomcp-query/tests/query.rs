//! The query crate's integration tests, built as one program; query_refusals keeps its own trial runner (1454).
#[path = "article_rights.rs"]
mod article_rights;
#[path = "article_search.rs"]
mod article_search;
#[path = "gene_resolution.rs"]
mod gene_resolution;
#[path = "health.rs"]
mod health;

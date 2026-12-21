//! The fetch crate's integration tests, built as one program (1454).
// Shared fixtures load once; each module imports them, since one file may not load twice.
#[path = "alphagenome.rs"]
mod alphagenome;
#[path = "batch.rs"]
mod batch;
#[path = "bundle.rs"]
mod bundle;
#[path = "cache.rs"]
mod cache;
#[path = "double_gzip.rs"]
mod double_gzip;
#[path = "support/early.rs"]
mod early;
#[path = "grpc_persistence.rs"]
mod grpc_persistence;
#[path = "grpc_worker.rs"]
mod grpc_worker;
#[path = "offline.rs"]
mod offline;
#[path = "paths.rs"]
mod paths;
#[path = "post.rs"]
mod post;
#[path = "quotas.rs"]
mod quotas;
#[path = "record.rs"]
mod record;
#[path = "retries.rs"]
mod retries;
mod support;
#[path = "support/timing.rs"]
mod timing;
#[path = "transport.rs"]
mod transport;
#[path = "xml.rs"]
mod xml;

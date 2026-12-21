//! Network-free checks for decoding saved source replies.
//!
//! BioMCP's fetch layer and its public source conversions share these, so a saved reply is
//! checked the same way whether it came over the network or from a file.
mod error;
pub use error::BadReply;
/// Bounded gRPC streams: limits, message framing and ZSTD expansion.
pub mod grpc;
/// Publisher links copied into records.
pub mod link;
/// Delimited text tables: CSV and TSV.
pub mod table;
/// Bounded XML documents and ordered inline text.
pub mod xml;

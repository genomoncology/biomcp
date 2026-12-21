//! Links a publisher copies into its records, such as ClinGen's online report.
//!
//! BioMCP's adapters check such a link through this whether or not the fetch layer is built, so
//! a saved reply's links are accepted and refused the same way a live reply's are.
use crate::BadReply;

/// Accept an HTTP(S) link with a host, as the WHATWG URL parser reads it; download policy does
/// not apply, so fragments and IP hosts stay valid. The caller keeps the original spelling.
pub fn check(raw: &str) -> Result<(), BadReply> {
    let parsed = url::Url::parse(raw).map_err(|_| BadReply)?;
    if matches!(parsed.scheme(), "http" | "https") && parsed.host().is_some() {
        Ok(())
    } else {
        Err(BadReply)
    }
}

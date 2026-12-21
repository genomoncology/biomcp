//! EMA publishes veterinary products alongside human medicines.
use biomcp_types::SourceNotice;

/// Whether the reference identifies an EMA veterinary product.
pub fn is_veterinary(reference: &str) -> bool {
    reference
        .get(..9)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("EMEA/V/C/"))
}

/// State the scope when a veterinary reference or name match was excluded.
pub fn veterinary_notice() -> SourceNotice {
    SourceNotice::RequestGuidance {
        data_date: None,
        message: "EMA veterinary products are out of scope. BioMCP covers human medicines.".into(),
        retry_after_seconds: None,
    }
}

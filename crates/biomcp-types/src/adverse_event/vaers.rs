//! CDC WONDER retains native aggregate cells and independent table metadata.
use crate::ResponseBody;
use serde::{Deserialize, Serialize};

biodata::wire_enum! { described
    /// One independent CDC WONDER grouping.
    VaersSection {
        /// Native reported symptom rows.
        Symptoms => "symptoms",
        /// Reports classified by native seriousness.
        Seriousness => "seriousness",
        /// Native age groups.
        Age => "age",
    }
}
biodata::wire_enum! { described
    /// Local VAERS row order; omitted keeps CDC WONDER's own order.
    VaersSort {
        /// Most Events Reported first across the whole source table; equal counts and rows
        /// without a count keep the source's order.
        Reports => "reports",
    }
}
impl VaersSection {
    /// Native grouping code.
    pub fn code(self) -> &'static str {
        match self {
            Self::Symptoms => "D8.V13-level2",
            Self::Seriousness => "D8.V10",
            Self::Age => "D8.V1",
        }
    }
}
/// Published native influenza types, each selecting an independent table.
/// Labels preserve the publisher's spelling and qualifications.
pub const VAERS_INFLUENZA: &[(&str, &str)] = &[
    ("FLU(H1N1)", "INFLUENZA (H1N1) MONOVALENT (INJECTED)"),
    (
        "FLUN(H1N1)",
        "INFLUENZA (H1N1) MONOVALENT, (INTRANASAL SPRAY)",
    ),
    ("FLUX(SEASONAL)", "INFLUENZA VIRUS VACCINE, NO BRAND NAME"),
    (
        "FLU4(SEASONAL)",
        "INFLUENZA VIRUS VACCINE, QUADRIVALENT (INJECTED)",
    ),
    (
        "FLUN4(SEASONAL)",
        "INFLUENZA VIRUS VACCINE, QUADRIVALENT (INTRANASAL SPRAY)",
    ),
    (
        "FLUA4(SEASONAL)",
        "INFLUENZA VIRUS VACCINE, QUADRIVALENT, ADJUVANT (INJECTED)",
    ),
    (
        "FLUC4(SEASONAL)",
        "INFLUENZA VIRUS VACCINE, QUADRIVALENT, CELL-CULTURE-DERIVED (INJECTED)",
    ),
    (
        "FLUR4(SEASONAL)",
        "INFLUENZA VIRUS VACCINE, QUADRIVALENT, RECOMBINANT (INJECTED)",
    ),
    (
        "FLU3(SEASONAL)",
        "INFLUENZA VIRUS VACCINE, TRIVALENT (INJECTED)",
    ),
    (
        "FLUN3(SEASONAL)",
        "INFLUENZA VIRUS VACCINE, TRIVALENT (INTRANASAL SPRAY)",
    ),
    (
        "FLUA3(SEASONAL)",
        "INFLUENZA VIRUS VACCINE, TRIVALENT, ADJUVANT (INJECTED)",
    ),
    (
        "FLUC3(SEASONAL)",
        "INFLUENZA VIRUS VACCINE, TRIVALENT, CELL-CULTURE-DERIVED (INJECTED)",
    ),
    (
        "FLUR3(SEASONAL)",
        "INFLUENZA VIRUS VACCINE, TRIVALENT, RECOMBINANT (INJECTED)",
    ),
    (
        "FLUX(H1N1)",
        "INFLUENZA(H1N1) MONOVALENT, UNKNOWN MANUFACTURER",
    ),
];
/// Resolve only exact supported vaccine codes or existing display names, ignoring case.
pub fn vaers_vaccine_code(text: &str) -> Option<&'static str> {
    if text.eq_ignore_ascii_case("MMR") {
        Some("MMR")
    } else if text.eq_ignore_ascii_case("COVID19") || text.eq_ignore_ascii_case("COVID-19 vaccine")
    {
        Some("COVID19")
    } else {
        VAERS_INFLUENZA
            .iter()
            .find_map(|(code, _)| text.eq_ignore_ascii_case(code).then_some(*code))
    }
}
/// One CDC WONDER summary table record, with BioMCP's reading boundary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(transform = summary_schema))]
pub struct VaersSummary {
    /// The source table; its rows are this page of the publisher's order, or of the whole table
    /// ordered by native count with --sort reports.
    #[serde(flatten)]
    pub table: biodata::VaersTable,
    /// Reviewed interpretation boundary.
    pub interpretation: Box<str>,
}
/// BioMCP orders and pages the table's rows, so their description says how.
#[cfg(feature = "schema")]
fn summary_schema(schema: &mut schemars::Schema) {
    super::response::describe_property(
        schema,
        "rows",
        "Native row order, or the whole table ordered by native count with --sort reports, with local paging.",
    );
}
impl ResponseBody for VaersSummary {
    const SCHEMA: &'static str = "biomcp.vaers-summary/6";
    type Query = super::AdverseEventSearch;
}

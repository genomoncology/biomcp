//! FDA companion diagnostic rows that state each of FDA's cells once, under one name in both tables.
use biodata::{
    CompanionBiomarkerText, CompanionRowLinks, CompanionRowText, DiagnosticDeviceId,
    FdaDrugApplication,
};
use serde::{Deserialize, Serialize};

/// A physical companion-table row; the two table layouts cannot acquire each other’s cells.
/// Each of FDA's cells is a named field holding its text once; both kinds lead with the row date
/// and the names both tables share.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum CompanionDiagnosticRow {
    /// One complete native individual table row.
    Individual {
        /// Row date and the cells both tables share.
        #[serde(flatten)]
        shared: CompanionRowText,
        /// FDA's two biomarker cells.
        #[serde(flatten)]
        biomarkers: CompanionBiomarkerText,
        /// With `--biomarker`: true when the biomarker cell names it only as "Not NAME", such as
        /// "Not MSI-High", so the row is for patients without it; absent otherwise, and kept
        /// whatever `--fields` names (1065).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[cfg_attr(feature = "schema", schemars(extend("x-kept" = true)))]
        biomarker_negated: bool,
        /// Row position, links, name match and the identifiers this row's cells own.
        #[serde(flatten)]
        owned: CompanionOwned,
    },
    /// One complete native group table row.
    Group {
        /// Row date and the cells both tables share.
        #[serde(flatten)]
        shared: CompanionRowText,
        /// Row position, links, name match and the identifiers this row's cells own.
        #[serde(flatten)]
        owned: CompanionOwned,
    },
}
/// What a row owns besides its cell text.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CompanionOwned {
    /// Zero-based physical data-row index in its table.
    pub index: u32,
    /// Links inside FDA's cells, under the name of the cell that holds them.
    #[serde(default, skip_serializing_if = "CompanionRowLinks::is_empty")]
    pub links: CompanionRowLinks,
    /// The cells whose text holds the `--name` text; absent without `--name`.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub name_match: Box<[CompanionColumn]>,
    /// How the row matched an application or a named partner; kept with selected fields.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    #[cfg_attr(feature = "schema", schemars(extend("x-kept" = true)))]
    pub matched: Box<[CompanionMatch]>,
    /// Device facts from this row’s own dedicated device cell only.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub device_ids: Box<[DiagnosticDeviceId]>,
    /// Unambiguous typed applications owned by this row’s drug cell; each one's link is in links.drug.
    #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
    pub drug_applications: Box<[FdaDrugApplication]>,
}
biodata::wire_enum! {
    /// A companion row cell that `--name` searches.
    CompanionColumn {
        /// The diagnostic name and manufacturer cell.
        Diagnostic => "diagnostic",
        /// The drug cell; in the group table, the drug group cell.
        Drug => "drug"
    }
}
biodata::wire_enum! {
    /// How an FDA row matched an application or named regimen partner.
    CompanionMatch {
        /// The row's own typed drug application matched.
        DrugApplication => "drug-application",
        /// FDA's drug cell explicitly named the partner in a combination.
        RegimenPartner => "regimen-partner"
    }
}
impl CompanionDiagnosticRow {
    /// What this row owns besides its cell text.
    pub fn owned(&self) -> &CompanionOwned {
        match self {
            Self::Individual { owned, .. } | Self::Group { owned, .. } => owned,
        }
    }
}

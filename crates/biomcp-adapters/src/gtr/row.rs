//! Rows of GTR's test-version report and the XML release fields BioMCP keeps, as decoded.
use biodata::GtrTestId;
use serde::Deserialize;

/// One row of GTR's test-version report under its native column names. Every cell is required,
/// so a row of another part never reads as a version; empty cells stay empty.
#[derive(Debug, Deserialize)]
pub(super) struct VersionRow {
    pub test_accession_ver: GtrTestId,
    pub name_of_laboratory: Box<str>,
    pub name_of_institution: Box<str>,
    pub facility_state: Box<str>,
    pub facility_postcode: Box<str>,
    pub facility_country: Box<str>,
    #[serde(rename = "CLIA_number")]
    pub clia_number: Box<str>,
    pub state_licenses: Box<str>,
    pub state_license_numbers: Box<str>,
    pub lab_test_id: Box<str>,
    pub last_touch_date: Box<str>,
    pub lab_test_name: Box<str>,
    pub manufacturer_test_name: Box<str>,
    pub test_development: Box<str>,
    pub lab_id: Box<str>,
    pub condition_identifiers: Box<str>,
    pub indication_types: Box<str>,
    pub inheritances: Box<str>,
    pub method_categories: Box<str>,
    pub methods: Box<str>,
    pub platforms: Box<str>,
    pub genes: Box<str>,
    pub drug_responses: Box<str>,
    pub now_current: Box<str>,
    #[serde(rename = "test_currStat")]
    pub test_current: Box<str>,
    #[serde(rename = "test_pubStat")]
    pub test_public: Box<str>,
    #[serde(rename = "lab_currStat")]
    pub laboratory_current: Box<str>,
    #[serde(rename = "lab_pubStat")]
    pub laboratory_public: Box<str>,
    pub test_create_date: Box<str>,
    pub test_deletion_date: Box<str>,
    pub test_order_code: Box<str>,
}
/// Written by `xml::rows` with an already checked accession/version.
#[derive(Debug, Deserialize)]
pub(super) struct XmlTest {
    #[serde(rename = "xml_test")]
    pub id: GtrTestId,
    /// Absent when the test lists none.
    pub specimens: Option<Vec<Box<str>>>,
    /// `Order/URL`: how to order the test.
    pub order_url: Option<Box<str>>,
    /// `TestURL`: the lab's page for the test.
    pub test_url: Option<Box<str>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct XmlLab {
    #[serde(rename = "xml_lab")]
    pub id: Box<str>,
    /// Absent when the lab lists none.
    pub certifications: Option<Vec<XmlCertification>>,
    pub address: Option<XmlAddress>,
    /// Display names of the lab's `Personnel` marked `IsDirector`.
    pub directors: Option<Vec<Box<str>>>,
}
/// The lab's public `MailingAddress`.
#[derive(Debug, Deserialize)]
pub(super) struct XmlAddress {
    pub lines: Option<Vec<Box<str>>>,
    pub city: Option<Box<str>>,
    pub state: Option<Box<str>>,
    pub postcode: Option<Box<str>>,
    pub country: Option<Box<str>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct XmlCertification {
    pub name: Box<str>,
    pub number: Option<Box<str>>,
    pub expiration_date: Option<Box<str>>,
}

//! A GTR test-version row and the XML release's test and laboratory rows as one BioData record.
use super::laboratory::{address, certifications};
use super::row::{VersionRow, XmlLab, XmlTest};
use biodata::{
    GtrLaboratory, GtrNativeStatus, GtrTestDetails, GtrTestHeader, GtrTestVersion, Text,
};

pub(super) fn optional(
    value: &str,
    field: &str,
    v: &VersionRow,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<Text> {
    // The retained GTR report defines empty native cells as absent (diagnostic slice field review).
    if value.is_empty() {
        return None;
    }
    crate::mapped::field_text(
        problems,
        biomcp_types::Source::Gtr,
        crate::mapped::record(&v.test_accession_ver),
        field,
        Some(crate::raw::Field::Value(value.to_owned())),
    )
}
/// The version's identity, name, laboratory, method categories and specimens.
pub(super) fn test_header(
    v: &VersionRow,
    xml: Option<&XmlTest>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> GtrTestHeader {
    {
        let mut converted = GtrTestHeader::new(v.test_accession_ver.clone());
        converted.name = optional(&v.lab_test_name, "lab_test_name", v, problems);
        converted.laboratory = crate::mapped::field_code_text(
            problems,
            biomcp_types::Source::Gtr,
            crate::mapped::record(&v.test_accession_ver),
            "lab_id",
            (!v.lab_id.is_empty()).then(|| crate::raw::Field::Value(v.lab_id.to_string())),
        )
        .map(|id| {
            let mut record = GtrLaboratory::new(id);
            record.name = optional(&v.name_of_laboratory, "name_of_laboratory", v, problems);
            record.institution =
                optional(&v.name_of_institution, "name_of_institution", v, problems);
            record.state = optional(&v.facility_state, "facility_state", v, problems);
            record.postcode = optional(&v.facility_postcode, "facility_postcode", v, problems);
            record.country = optional(&v.facility_country, "facility_country", v, problems);
            record
        });
        converted.method_categories = v
            .method_categories
            .split('|')
            .filter_map(|value| optional(value, "method_categories", v, problems))
            .collect();
        converted.specimens = xml
            .filter(|x| x.id == v.test_accession_ver)
            .into_iter()
            .flat_map(|x| x.specimens.iter().flatten())
            .filter_map(|value| optional(value, "SpecimenType", v, problems))
            .collect();
        converted
    }
}

/// The version's flags, dates, codes and the laboratory's registry details from the XML release.
fn details(
    v: &VersionRow,
    xml: Option<&XmlTest>,
    lab: Option<&XmlLab>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> GtrTestDetails {
    let lab = lab.filter(|lab| *lab.id == *v.lab_id);
    let test = xml.filter(|x| x.id == v.test_accession_ver);
    let laboratory_certifications = certifications(lab, v, problems);
    let laboratory_address = lab
        .and_then(|lab| lab.address.as_ref())
        .and_then(|a| address(a, v, problems));
    let laboratory_directors: Box<[_]> = lab
        .into_iter()
        .flat_map(|lab| lab.directors.iter().flatten())
        .filter_map(|d| optional(d, "Personnel/DisplayName", v, problems))
        .collect();
    let order_url = test
        .and_then(|t| t.order_url.as_deref())
        .and_then(|u| optional(u, "Order/URL", v, problems));
    let test_url = test
        .and_then(|t| t.test_url.as_deref())
        .and_then(|u| optional(u, "TestURL", v, problems));
    {
        let mut record = GtrTestDetails::new(
            GtrNativeStatus::new(
                v.now_current.clone(),
                v.test_current.clone(),
                v.test_public.clone(),
                v.laboratory_current.clone(),
                v.laboratory_public.clone(),
            ),
            v.test_deletion_date.clone(),
            v.manufacturer_test_name.clone(),
            v.test_development.clone(),
            v.lab_test_id.clone(),
            v.test_order_code.clone(),
            v.clia_number.clone(),
            v.state_licenses.clone(),
            v.state_license_numbers.clone(),
        );
        record.last_touch_date = optional(&v.last_touch_date, "last_touch_date", v, problems);
        record.test_create_date = optional(&v.test_create_date, "test_create_date", v, problems);
        record.laboratory_certifications = laboratory_certifications;
        record.laboratory_address = laboratory_address;
        record.laboratory_directors = laboratory_directors;
        record.order_url = order_url;
        record.test_url = test_url;
        record
    }
}
/// The BioData test version for a report row, with the XML release's test and laboratory rows.
pub(super) fn version(
    v: &VersionRow,
    xml: Option<&XmlTest>,
    lab: Option<&XmlLab>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> GtrTestVersion {
    GtrTestVersion::new(
        test_header(v, xml, problems),
        details(v, xml, lab, problems),
        v.genes.clone(),
        v.condition_identifiers.clone(),
        v.indication_types.clone(),
        v.inheritances.clone(),
        v.methods.clone(),
        v.platforms.clone(),
        v.drug_responses.clone(),
    )
}

//! Map a laboratory’s registry contact and certification fields.
use super::{
    row::{VersionRow, XmlAddress, XmlLab},
    version::optional,
};
use biodata::{GtrLabAddress, GtrLabCertification};

/// The lab's named certifications as published.
pub(super) fn certifications(
    lab: Option<&XmlLab>,
    v: &VersionRow,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Box<[GtrLabCertification]> {
    lab.into_iter()
        .flat_map(|lab| lab.certifications.iter().flatten())
        .filter_map(|c| {
            Some({
                let mut record = GtrLabCertification::new(optional(
                    &c.name,
                    "LabCertification/Name",
                    v,
                    problems,
                )?);
                record.number = c
                    .number
                    .as_deref()
                    .and_then(|n| optional(n, "LabCertification/Number", v, problems));
                record.expiration_date = c
                    .expiration_date
                    .as_deref()
                    .and_then(|d| optional(d, "LabCertification/ExpirationDate", v, problems));
                record
            })
        })
        .collect()
}
/// The lab's published mailing address; absent when none of its parts is readable.
pub(super) fn address(
    a: &XmlAddress,
    v: &VersionRow,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<GtrLabAddress> {
    let mut part = |value: Option<&str>, field: &str| {
        value.and_then(|x| optional(x, &format!("MailingAddress/{field}"), v, problems))
    };
    let lines: Box<[_]> = a
        .lines
        .iter()
        .flatten()
        .filter_map(|l| part(Some(&**l), "Line"))
        .collect();
    let out = {
        let mut record = GtrLabAddress::default();
        record.lines = lines;
        record.city = part(a.city.as_deref(), "City");
        record.state = part(a.state.as_deref(), "State");
        record.postcode = part(a.postcode.as_deref(), "PostCode");
        record.country = part(a.country.as_deref(), "Country");
        record
    };
    let empty = out.lines.is_empty()
        && out.city.is_none()
        && out.state.is_none()
        && out.postcode.is_none()
        && out.country.is_none();
    (!empty).then_some(out)
}

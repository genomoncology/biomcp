//! Map published organization details with rejected fields disclosed once.
use super::organization_raw::{Organization, Page};
use crate::{Mapped, mapped::Problems};
use biodata::{TrialCoordinates, TrialOrganization};
use biomcp_types::Source;
pub(super) fn page(raw: Page) -> Mapped<Vec<TrialOrganization>> {
    let mut problems = Vec::new();
    let value = raw
        .data
        .into_iter()
        .map(|row| organization(row, &mut problems))
        .collect();
    Mapped {
        refusals: crate::Refusal::None,
        value,
        problems,
    }
}

fn organization(row: Organization, problems: &mut Vec<biomcp_types::Problem>) -> TrialOrganization {
    let mut p = Problems {
        source: Source::Nci,
        record: None,
        list: Vec::new(),
    };
    let value = {
        let mut record = TrialOrganization::default();
        record.name = p.source_field("name", row.name);
        record.count = p.field("count", row.count);
        record.city = p.source_field("org_city", row.org_city);
        record.state_or_province =
            p.source_field("org_state_or_province", row.org_state_or_province);
        record.country = p.source_field("org_country", row.org_country);
        record.address_line_1 = p.source_field("org_address_line_1", row.org_address_line_1);
        record.address_line_2 = p.source_field("org_address_line_2", row.org_address_line_2);
        record.postal_code = p.field("org_postal_code", row.org_postal_code);
        record.family = p.source_field("org_family", row.org_family);
        record.email = p.field("org_email", row.org_email);
        record.fax = p.field("org_fax", row.org_fax);
        record.contact_name = p.source_field("contact_name", row.contact_name);
        record.contact_phone = p.field("contact_phone", row.contact_phone);
        record.contact_email = p.field("contact_email", row.contact_email);
        record.coordinates = p.optional(
            "org_coordinates",
            row.org_coordinates.map(|v| {
                v.value()
                    .ok_or(())
                    .and_then(|v| TrialCoordinates::new(v.0.lat, v.0.lon).map_err(|_| ()))
            }),
        );
        record.va = p.optional("org_va", row.org_va.map(|v| v.value().ok_or(())));
        record
    };
    problems.extend(p.list);
    value
}

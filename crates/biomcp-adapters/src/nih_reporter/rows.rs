//! RePORTER award rows as BioData grants, shared by the live search and the saved-reply conversion.
use crate::mapped::Problems;
use biodata::{Grant, GrantInstitute, GrantInvestigator, GrantOrganization};
use biomcp_decode::BadReply;
use biomcp_types::Source;
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Page {
    pub(super) meta: Meta,
    pub(super) results: Vec<Row>,
}
#[derive(Deserialize)]
pub(super) struct Meta {
    pub(super) total: u64,
}
#[derive(Deserialize)]
pub(super) struct Row {
    pub(super) project_num: Option<String>,
    subproject_id: Option<String>,
    core_project_num: Option<String>,
    fiscal_year: Option<u32>,
    project_title: Option<String>,
    activity_code: Option<String>,
    organization: Option<Organization>,
    agency_ic_admin: Option<Institute>,
    award_amount: Option<u64>,
    principal_investigators: Option<Vec<Investigator>>,
    project_start_date: Option<String>,
    project_end_date: Option<String>,
    project_detail_url: Option<String>,
}
#[derive(Deserialize)]
struct Organization {
    org_name: Option<String>,
    org_city: Option<String>,
    org_state: Option<String>,
    org_country: Option<String>,
}
#[derive(Deserialize)]
struct Institute {
    abbreviation: Option<String>,
    name: Option<String>,
}
#[derive(Deserialize)]
struct Investigator {
    profile_id: Option<u64>,
    full_name: Option<String>,
    is_contact_pi: Option<bool>,
}
impl Page {
    /// The check a live read applies: a page never holds more rows than its total.
    pub(super) fn checked(&self) -> Result<(), BadReply> {
        if self.results.len() as u64 <= self.meta.total {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}

/// Turn a saved RePORTER `/v2/projects/search` reply into its BioData award rows, with no
/// network. A row without a project number or fiscal year is left out, as BioMCP refuses it, and
/// BioMCP maps the rest the same way.
pub fn to_grants(reply: &[u8]) -> Result<Vec<Grant>, crate::ConvertError> {
    let page: Page = crate::convert::json(reply)?;
    page.checked()?;
    let mut refusals = crate::Refusal::None;
    Ok(page
        .results
        .into_iter()
        .filter_map(|row| {
            let mut p = Problems {
                source: Source::NihReporter,
                record: None,
                list: Vec::new(),
            };
            grant(&mut p, row, &mut refusals)
        })
        .collect())
}
/// RePORTER sends empty strings for values it does not have.
pub(super) fn present(value: Option<&String>) -> Option<&str> {
    value.map(String::as_str).filter(|v| !v.trim().is_empty())
}
/// RePORTER dates are midnight timestamps; keep the date.
fn date(value: Option<&String>) -> Option<&str> {
    present(value).map(|v| v.split('T').next().unwrap_or(v))
}
pub(super) fn grant(p: &mut Problems, row: Row, refusals: &mut crate::Refusal) -> Option<Grant> {
    let project = p.member(
        "project_num",
        present(row.project_num.as_ref())
            .ok_or(())
            .and_then(|project| biodata::Text::new(project).map_err(|_| ())),
        refusals,
    )?;
    let fiscal_year = p.member("fiscal_year", row.fiscal_year.ok_or(()), refusals)?;
    let organization = row.organization.as_ref().and_then(|org| {
        let organization = {
            let mut record = GrantOrganization::default();
            record.name = p.text("organization.org_name", present(org.org_name.as_ref()));
            record.city = p.text("organization.org_city", present(org.org_city.as_ref()));
            record.state = p.text("organization.org_state", present(org.org_state.as_ref()));
            record.country = p.text(
                "organization.org_country",
                present(org.org_country.as_ref()),
            );
            record
        };
        (organization != GrantOrganization::default()).then_some(organization)
    });
    let institute = row.agency_ic_admin.as_ref().and_then(|ic| {
        let abbreviation = p.checked_text(
            "agency_ic_admin.abbreviation",
            present(ic.abbreviation.as_ref()),
        )?;
        Some({
            let mut record = GrantInstitute::new(abbreviation);
            record.name = p.text("agency_ic_admin.name", present(ic.name.as_ref()));
            record
        })
    });
    let investigators = row
        .principal_investigators
        .iter()
        .flatten()
        .filter_map(|pi| {
            Some({
                let mut record = GrantInvestigator::new(p.text(
                    "principal_investigators.full_name",
                    present(pi.full_name.as_ref()),
                )?);
                record.contact = pi.is_contact_pi == Some(true);
                record.profile_id = pi.profile_id;
                record
            })
        })
        .collect();
    Some({
        let mut record = Grant::new(project, fiscal_year);
        record.subproject = p.checked_text("subproject_id", present(row.subproject_id.as_ref()));
        record.core_project =
            p.checked_text("core_project_num", present(row.core_project_num.as_ref()));
        record.title = p.text("project_title", present(row.project_title.as_ref()));
        record.activity = p.checked_text("activity_code", present(row.activity_code.as_ref()));
        record.institute = institute;
        record.organization = organization;
        record.award_amount = row.award_amount;
        record.start = p.checked_text("project_start_date", date(row.project_start_date.as_ref()));
        record.end = p.checked_text("project_end_date", date(row.project_end_date.as_ref()));
        record.investigators = investigators;
        record.url = p.checked_text(
            "project_detail_url",
            present(row.project_detail_url.as_ref()),
        );
        record
    })
}

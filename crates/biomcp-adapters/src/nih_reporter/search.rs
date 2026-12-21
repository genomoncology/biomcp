//! One NIH RePORTER project search page and its checked reply.
use super::rows::{Page, grant, present};
use crate::mapped::Problems;
use crate::quotas;
use biodata::{Grant, Text};
use biomcp_fetch::{Endpoint, Freshness, Leg, Read, RequestError, SourceSpec};
use biomcp_types::{GrantSearch, Problem, Source};
use serde::Serialize;
use std::time::Duration;

/// Public NIH RePORTER API policy.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "NIH RePORTER public data; at most one request per second, large jobs off-hours",
        url: "https://api.reporter.nih.gov/",
        usage: biomcp_types::Use::Open,
    },
    source: Source::NihReporter,
    base: "https://api.reporter.nih.gov",
    key: biomcp_fetch::KeyUse::None,
    quota: &quotas::NIH_REPORTER,
    deadline: Duration::from_secs(30),
    command_budget: Some(Duration::from_secs(35)),
};
const SEARCH: Endpoint = SPEC
    .post_json("/v2/projects/search")
    .idempotent()
    .fresh(Freshness::Days(1));

/// Text fields RePORTER matches: title, abstract and terms, as its own site searches.
const TEXT_FIELDS: &str = "projecttitle,abstracttext,terms";
/// The only fields asked for; abstracts and other grantee text stay at RePORTER.
const FIELDS: &[&str] = &[
    "ApplId",
    "ProjectNum",
    "SubprojectId",
    "CoreProjectNum",
    "FiscalYear",
    "ProjectTitle",
    "ActivityCode",
    "Organization",
    "AgencyIcAdmin",
    "AwardAmount",
    "PrincipalInvestigators",
    "ProjectStartDate",
    "ProjectEndDate",
    "ProjectDetailUrl",
];

#[derive(Serialize)]
struct Body<'a> {
    criteria: Criteria<'a>,
    include_fields: &'static [&'static str],
    offset: u32,
    limit: u32,
}
#[derive(Serialize)]
struct Criteria<'a> {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pi_names: Vec<Name<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pi_profile_ids: Vec<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    advanced_text_search: Option<TextSearch<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    org_names: Vec<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    fiscal_years: Vec<u32>,
}
#[derive(Serialize)]
struct Name<'a> {
    any_name: &'a str,
}
#[derive(Serialize)]
struct TextSearch<'a> {
    operator: &'static str,
    search_field: &'static str,
    search_text: &'a str,
}

impl biomcp_fetch::Reply for Page {
    fn check(&self) -> Result<(), biomcp_fetch::BadReply> {
        self.checked()
    }
}
/// One page of RePORTER award rows, RePORTER's total for the same criteria, and the fields
/// RePORTER sent that could not be read.
pub fn search(
    leg: &Leg<'_>,
    query: &GrantSearch,
) -> Result<(crate::NativeWindow<Grant>, Vec<Problem>), RequestError> {
    let body = body(query);
    let received = leg.call(&SEARCH, biomcp_fetch::Input::json(&[], &body), Read::json())?;
    let page: Page = received.value;
    let mut problems = Vec::new();
    let count = page.results.len() as u32;
    let mut rows = Vec::new();
    let mut refusals = crate::Refusal::None;
    for (index, row) in page.results.into_iter().enumerate() {
        let mut p = Problems {
            source: Source::NihReporter,
            record: present(row.project_num.as_ref())
                .and_then(crate::mapped::record)
                .or_else(|| {
                    crate::mapped::record(format!(
                        "offset {}",
                        u64::from(query.offset()) + index as u64
                    ))
                }),
            list: Vec::new(),
        };
        let grant = grant(&mut p, row, &mut refusals);
        for problem in p.list {
            if !problems.contains(&problem) {
                problems.push(problem);
            }
        }
        rows.extend(grant);
    }
    Ok((
        crate::NativeWindow::new(
            rows,
            query.offset(),
            query.limit(),
            Some(page.meta.total),
            count,
            refusals,
        ),
        problems,
    ))
}
fn body(query: &GrantSearch) -> Body<'_> {
    Body {
        criteria: Criteria {
            pi_names: query
                .investigator()
                .map(|name| Name {
                    any_name: name.as_str(),
                })
                .into_iter()
                .collect(),
            pi_profile_ids: query.investigator_id().into_iter().collect(),
            advanced_text_search: query.query().map(|text| TextSearch {
                operator: "and",
                search_field: TEXT_FIELDS,
                search_text: text.as_str(),
            }),
            org_names: query.organization().map(Text::as_str).into_iter().collect(),
            fiscal_years: query.fiscal_year().into_iter().collect(),
        },
        include_fields: FIELDS,
        offset: query.offset(),
        limit: query.limit(),
    }
}
/// Health asks for one known award row.
pub(crate) fn probe(leg: &Leg<'_>) -> Result<(), RequestError> {
    #[derive(Serialize)]
    struct Probe {
        criteria: ProbeCriteria,
        include_fields: &'static [&'static str],
        limit: u32,
    }
    #[derive(Serialize)]
    struct ProbeCriteria {
        project_nums: [&'static str; 1],
    }
    let body = Probe {
        criteria: ProbeCriteria {
            project_nums: ["5P50CA265826-04"],
        },
        include_fields: &["ApplId"],
        limit: 1,
    };
    leg.probe(&SEARCH, biomcp_fetch::Input::json(&[], &body))
}

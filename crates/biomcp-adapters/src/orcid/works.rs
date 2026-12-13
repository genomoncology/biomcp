use super::raw::{Wrapped, optional};
use crate::{
    Mapped,
    mapped::{Problems, record},
    raw::Field,
};
use biodata::{
    OrcidAssertionSource, OrcidClientId, OrcidExternalId, OrcidId, OrcidPublicVisibility,
    OrcidWorkAssertion, OrcidWorkGroup, Text,
};
use biomcp_fetch::{BadReply, Reply};
use biomcp_types::Source;
use serde::Deserialize;
use std::num::NonZeroU64;
#[derive(Deserialize)]
pub(super) struct Works {
    pub path: String,
    group: Vec<Field<Group>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Group {
    external_ids: Option<Field<Identifiers>>,
    work_summary: Option<Field<Vec<Field<Assertion>>>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Identifiers {
    external_id: Vec<Field<ExternalId>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct ExternalId {
    external_id_type: Option<Field<Text>>,
    external_id_value: Text,
    external_id_relationship: Option<Field<Text>>,
    external_id_url: Option<Field<Url>>,
}
#[derive(Deserialize)]
struct Url {
    value: Text,
}
impl Identifiers {
    fn convert(self, problems: &mut Problems) -> Box<[OrcidExternalId]> {
        self.external_id
            .into_iter()
            .filter_map(|id| {
                let id = problems.required("external_ids", id.value())?;
                Some({
                    let mut record = OrcidExternalId::new(
                        problems.field("external_ids", id.external_id_type).into(),
                        id.external_id_value,
                    );
                    record.relationship = optional(
                        problems,
                        "external_ids.relationship",
                        id.external_id_relationship,
                    );
                    record.url =
                        optional(problems, "external_ids.url", id.external_id_url).map(|v| v.value);
                    record
                })
            })
            .collect()
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Assertion {
    path: Option<Field<String>>,
    put_code: Option<Field<NonZeroU64>>,
    visibility: Option<String>,
    title: Option<Field<Title>>,
    #[serde(rename = "type")]
    work_type: Option<Field<Text>>,
    publication_date: Option<Field<Date>>,
    journal_title: Option<Field<Wrapped>>,
    url: Option<Field<Url>>,
    external_ids: Option<Field<Identifiers>>,
    source: Option<Field<Origin>>,
    display_index: Option<Field<Text>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Title {
    title: Option<Field<Wrapped>>,
    subtitle: Option<Field<Wrapped>>,
    translated_title: Option<Field<TranslatedTitle>>,
}
#[derive(Deserialize)]
struct TranslatedTitle {
    #[serde(deserialize_with = "crate::native_text::deserialize")]
    content: biodata::Text,
}
#[derive(Deserialize)]
struct Date {
    year: DatePart,
    month: Option<DatePart>,
    day: Option<DatePart>,
}
#[derive(Deserialize)]
struct DatePart {
    value: Box<str>,
}
impl Date {
    fn convert(self) -> biodata::PublisherDate {
        let year = &*self.year.value;
        let month = self.month.as_ref().map(|part| &*part.value);
        let day = self.day.as_ref().map(|part| &*part.value);
        let parsed = || {
            biodata::PartialDate::new(
                year.parse().map_err(|_| BadReply)?,
                month.map(str::parse).transpose().map_err(|_| BadReply)?,
                day.map(str::parse).transpose().map_err(|_| BadReply)?,
            )
            .map_err(|_| BadReply)
        };
        match parsed() {
            Ok(date) => date.into(),
            Err(_) => {
                let text = match (month, day) {
                    (Some(month), Some(day)) => format!("{year}-{month}-{day}"),
                    (Some(month), None) => format!("{year}-{month}"),
                    (None, Some(day)) => format!("{year}--{day}"),
                    (None, None) => year.to_owned(),
                };
                biodata::PublisherDate::SourceText(text.into())
            }
        }
    }
}

#[derive(Deserialize)]
struct Identity<T> {
    path: T,
}
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Origin {
    source_orcid: Option<Field<Identity<OrcidId>>>,
    source_client_id: Option<Field<Identity<OrcidClientId>>>,
    source_name: Option<Field<Wrapped>>,
    assertion_origin_orcid: Option<Field<Identity<OrcidId>>>,
    assertion_origin_client_id: Option<Field<Identity<OrcidClientId>>>,
    assertion_origin_name: Option<Field<Wrapped>>,
}
impl Origin {
    fn convert(self, problems: &mut Problems) -> OrcidAssertionSource {
        {
            let mut record = OrcidAssertionSource::default();
            record.source_orcid =
                optional(problems, "source.source_orcid", self.source_orcid).map(|v| v.path);
            record.source_client_id =
                optional(problems, "source.source_client_id", self.source_client_id)
                    .map(|v| v.path);
            record.source_name =
                optional(problems, "source.source_name", self.source_name).map(|v| v.value);
            record.assertion_origin_orcid = optional(
                problems,
                "source.assertion_origin_orcid",
                self.assertion_origin_orcid,
            )
            .map(|v| v.path);
            record.assertion_origin_client_id = optional(
                problems,
                "source.assertion_origin_client_id",
                self.assertion_origin_client_id,
            )
            .map(|v| v.path);
            record.assertion_origin_name = optional(
                problems,
                "source.assertion_origin_name",
                self.assertion_origin_name,
            )
            .map(|v| v.value);
            record
        }
    }
}
impl Assertion {
    fn convert(mut self, prefix: &str, problems: &mut Problems) -> Option<OrcidWorkAssertion> {
        let path = problems.required_field("path", self.path.take())?;
        problems.record = record(&path);
        let put_code = problems.required_field("put_code", self.put_code.take())?;
        if path != format!("{prefix}/work/{put_code}") {
            problems.required::<()>("path", None);
            return None;
        }
        let (title, subtitle, translated_title) = optional(problems, "title", self.title)
            .map(|v| {
                (
                    optional(problems, "title", v.title).map(|v| v.value),
                    optional(problems, "subtitle", v.subtitle).map(|v| v.value),
                    optional(problems, "translated_title", v.translated_title).map(|v| v.content),
                )
            })
            .unwrap_or_default();
        Some({
            let mut record = OrcidWorkAssertion::new(put_code, OrcidPublicVisibility::Public);
            record.title = title;
            record.subtitle = subtitle;
            record.translated_title = translated_title;
            record.work_type = optional(problems, "work_type", self.work_type);
            record.publication_date =
                optional(problems, "publication_date", self.publication_date).map(Date::convert);
            record.journal_title =
                optional(problems, "journal_title", self.journal_title).map(|v| v.value);
            record.url = optional(problems, "url", self.url).map(|v| v.value);
            record.external_ids = optional(problems, "external_ids", self.external_ids)
                .map(|v| v.convert(problems))
                .unwrap_or_default();
            record.source = optional(problems, "source", self.source).map(|v| v.convert(problems));
            record.display_index = optional(problems, "display_index", self.display_index);
            record
        })
    }
}
impl Works {
    pub(super) fn identity(&self, id: &OrcidId) -> bool {
        self.path == format!("/{id}/works")
    }
    pub(super) fn groups(self) -> Mapped<Box<[OrcidWorkGroup]>> {
        let mut problems = Problems {
            source: Source::Orcid,
            record: record(&self.path),
            list: Vec::new(),
        };
        let prefix = self.path.strip_suffix("/works").unwrap_or("");
        let mut refusals = crate::Refusal::None;
        let value = self
            .group
            .into_iter()
            .filter_map(|g| {
                problems.record = record(&self.path);
                let g = problems.member("group", g.value().ok_or(()), &mut refusals)?;
                let summaries = problems.member(
                    "work_summary",
                    g.work_summary.and_then(Field::value).ok_or(()),
                    &mut refusals,
                )?;
                let mut group_refusals = crate::Refusal::None;
                let assertions: Box<[_]> = summaries
                    .into_iter()
                    .filter_map(|s| {
                        problems.record = record(&self.path);
                        let Some(s) = problems.field("work_summary", Some(s)) else {
                            group_refusals = crate::Refusal::Refused;
                            return None;
                        };
                        if s.visibility.as_deref() != Some("public") {
                            return None;
                        }
                        match s.convert(prefix, &mut problems) {
                            Some(row) => Some(row),
                            None => {
                                group_refusals = crate::Refusal::Refused;
                                None
                            }
                        }
                    })
                    .collect();
                refusals.include(group_refusals);
                if assertions.is_empty() {
                    if group_refusals == crate::Refusal::Refused {
                        problems.member::<(), _>("group", Err(()), &mut refusals);
                    }
                    None
                } else {
                    problems.record = record(&self.path);
                    let external_ids = optional(&mut problems, "external_ids", g.external_ids)
                        .map(|v| v.convert(&mut problems))
                        .unwrap_or_default();
                    Some({
                        let mut record = OrcidWorkGroup::default();
                        record.external_ids = external_ids;
                        record.assertions = assertions;
                        record
                    })
                }
            })
            .collect();
        Mapped {
            refusals,
            value,
            problems: problems.list,
        }
    }
}
impl Reply for Works {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

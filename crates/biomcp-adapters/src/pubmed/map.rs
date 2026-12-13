use biodata::PublicationType as P;
pub(crate) fn publication_type(s: &str) -> Option<P> {
    Some(match s {
        "Randomized Controlled Trial" => P::RandomizedControlledTrial,
        "Clinical Trial" => P::ClinicalTrial,
        "Clinical Trial, Phase I" => P::ClinicalTrialPhase1,
        "Clinical Trial, Phase II" => P::ClinicalTrialPhase2,
        "Clinical Trial, Phase III" => P::ClinicalTrialPhase3,
        "Clinical Trial, Phase IV" => P::ClinicalTrialPhase4,
        "Meta-Analysis" => P::MetaAnalysis,
        "Systematic Review" => P::SystematicReview,
        "Review" => P::Review,
        "Practice Guideline" => P::PracticeGuideline,
        "Guideline" => P::Guideline,
        "Case Reports" => P::CaseReport,
        "Observational Study" => P::ObservationalStudy,
        "Multicenter Study" => P::MulticenterStudy,
        "Letter" => P::Letter,
        "Comment" => P::Comment,
        "Editorial" => P::Editorial,
        "Preprint" => P::Preprint,
        "Retracted Publication" => P::RetractedPublication,
        "Retraction of Publication" => P::RetractionNotice,
        "Published Erratum" => P::Erratum,
        _ => return None,
    })
}
fetch! {
use super::date::{date, reported};
use super::raw::{Summary, SummaryRow, SummaryValue};
use crate::mapped::record as record_text;
use crate::mapped::{Problems, field_text, push_problem};
use crate::{Mapped, raw::Field};
use biodata::{Pmid, PublisherDate};

use biodata::ArticleCitation;
use biomcp_types::{Problem, Source};
/// Preserve selected identities when a summary is absent, invalid or mismatched.
pub(super) fn summaries(reply: Summary, ids: &[Box<str>]) -> Mapped<Vec<ArticleCitation>> {
    let mut problems = Vec::new();
    let mut value = Vec::new();
    let mut refusals = crate::Refusal::None;
    for id in ids {
        let mapped = matches!(reply.result.get(id.as_ref()), Some(SummaryValue::Row(_)));
        if !mapped {
            push_problem(&mut problems, Source::PubMed, record_text(id), "summary");
        }
    }
    for (key, row) in reply.result {
        if key == "uids" {
            continue;
        }
        if !ids.iter().any(|id| id.as_ref() == key) {
            refusals = crate::Refusal::Refused;
            push_problem(&mut problems, Source::PubMed, record_text(&key), "pmid");
            continue;
        }
        let header = match row {
            SummaryValue::Row(row) => header(*row, &key, &mut problems),
            _ => None,
        };
        if let Some(header) = header {
            value.push(header);
        } else {
            refusals = crate::Refusal::Refused;
            push_problem(&mut problems, Source::PubMed, record_text(&key), "summary");
        }
    }
    Mapped {
        refusals,
        value,
        problems,
    }
}
pub(super) fn author_summaries(
    reply: Summary,
    ids: &[Box<str>],
) -> Mapped<Vec<biomcp_types::AuthorPublication>> {
    let mut authors = std::collections::BTreeMap::new();
    let mut problems = Vec::new();
    for (key, row) in &reply.result {
        if let SummaryValue::Row(row) = row {
            let mut context = Problems {
                source: Source::PubMed,
                record: record_text(key),
                list: Vec::new(),
            };
            let names: Box<[_]> = row
                .authors
                .as_ref()
                .and_then(|field| context.required("authors", field.as_ref()))
                .into_iter()
                .flatten()
                .filter_map(|field| {
                    let author = context.required("authors", field.as_ref())?;
                    context.text("authors", Some(&author.name))
                })
                .collect();
            authors.insert(key.clone(), names);
            problems.extend(context.list);
        }
    }
    let mut mapped = summaries(reply, ids);
    mapped.value.sort_by_key(|paper| {
        paper
            .pmid
            .as_ref()
            .and_then(|id| {
                ids.iter()
                    .position(|value| value.as_ref() == id.to_string())
            })
            .unwrap_or(usize::MAX)
    });
    problems.extend(mapped.problems);
    let mut value = Vec::new();
    let mut refusals = mapped.refusals;
    for paper in mapped.value {
        let names = match paper
            .pmid
            .as_ref()
            .and_then(|id| authors.remove(&id.to_string()))
        {
            Some(names) => names,
            None => {
                refusals = crate::Refusal::Refused;
                push_problem(&mut problems, Source::PubMed, None, "authors");
                continue;
            }
        };
        value.push(biomcp_types::AuthorPublication {
            paper,
            names: biodata::AuthorList::new(names),
            authors_omitted: None,
        });
    }
    Mapped {
        value,
        problems,
        refusals,
    }
}
fn header(row: SummaryRow, key: &str, problems: &mut Vec<Problem>) -> Option<ArticleCitation> {
    if row.error.is_some() {
        return None;
    }
    let id = row.uid.and_then(Field::value)?;
    if key.parse::<Pmid>().ok() != Some(id) {
        return None;
    }
    let title = field_text(
        problems,
        Source::PubMed,
        record_text(key),
        "title",
        row.title,
    );
    let journal = field_text(
        problems,
        Source::PubMed,
        record_text(key),
        "journal",
        row.fulljournalname,
    );
    let mut context = Problems {
        source: Source::PubMed,
        record: record_text(key),
        list: Vec::new(),
    };
    let date = optional_date(row.pubdate, "date", &mut context);
    let electronic_date = optional_date(row.epubdate, "electronic_date", &mut context)
        .filter(|electronic| electronic.date().is_none_or(|value| date.as_ref().and_then(PublisherDate::date) != Some(value)));
    let authors = row
        .authors
        .and_then(|v| context.required("authors", v.value()))
        .unwrap_or_default();
    let author_count = u32::try_from(authors.len()).ok()?;
    let first_author = authors
        .into_iter()
        .next()
        .and_then(|v| context.required("first_author", v.value()))
        .and_then(|a| context.text("first_author", Some(&a.name)));
    let types = publication_types(row.pubtype, &mut context);
    let mut doi = None;
    let mut pmcid = None;
    for item in row
        .articleids
        .and_then(|v| context.required("articleids", v.value()))
        .unwrap_or_default()
    {
        let Some(item) = item.value() else {
            push_problem(problems, Source::PubMed, record_text(key), "articleids");
            continue;
        };
        match item.idtype.as_str() {
            "doi" => {
                doi = context.optional("doi", Some(item.value.parse()));
            }
            "pmc" => {
                pmcid = context.optional("pmcid", Some(item.value.parse()));
            }
            _ => {}
        }
    }
    problems.extend(context.list);
    Some({
        let mut record = ArticleCitation::new(author_count);
        record.pmid = Some(id);
        record.doi = doi;
        record.pmcid = pmcid;
        record.title = title;
        record.journal = journal;
        record.date = date;
        record.electronic_date = electronic_date;
        record.types = types;
        record.first_author = first_author;
        record
    })
}
fn publication_types(value: Option<Field<Vec<Field<String>>>>, context: &mut Problems) -> Box<[P]> {
    value
        .and_then(|v| context.required("types", v.value()))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| {
            let s = context.required("types", v.value())?;
            context.checked_text("types", Some(&s))
        })
        .filter_map(|s| publication_type(s.as_str()))
        .collect()
}

fn optional_date(
    value: Option<Field<String>>,
    field: &str,
    problems: &mut Problems,
) -> Option<PublisherDate> {
    let value = problems.required(field, value?.value())?;
    Some(reported(&value, date(&value)))
}
}

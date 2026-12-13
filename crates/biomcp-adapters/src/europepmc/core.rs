//! Checked Europe PMC core records and their JATS document boundary.
use super::{SPEC, fragment::fragment};
use crate::native_text::NativeText;
use crate::{
    Mapped,
    mapped::{Problems, record as provenance},
    raw::Field,
};
use crate::{jats, pmc_oa};
use biodata::{Doi, EuropePmcId, PartialDate, Pmcid, Pmid, Text};
use biomcp_fetch::Input;

use biodata::AbstractPart;
use biomcp_fetch::{Arg, BadReply, Endpoint, Freshness, Leg, Reply, ReplyMetadata, RequestError};
use biomcp_types::Article;
use serde::Deserialize;
const CORE: Endpoint = SPEC.get("/").fresh(Freshness::Days(1));
const FULLTEXT: Endpoint = SPEC.get("/").fresh(Freshness::Days(7));
#[derive(Deserialize)]
struct Raw {
    result: Record,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    id: String,
    source: String,
    pmcid: Option<Field<Pmcid>>,
    journal_info: Option<Field<JournalInfo>>,
    pmid: Option<Field<Pmid>>,
    doi: Option<Field<Doi>>,
    title: Option<Field<NativeText>>,
    first_publication_date: Option<Field<PartialDate>>,
    author_list: Option<Field<Authors>>,
    abstract_text: Option<Field<String>>,
    pub_type_list: Option<Field<Types>>,
    license: Option<Field<String>>,
    book_or_report_details: Option<Field<Publisher>>,
}
#[derive(Deserialize)]
struct Authors {
    author: Vec<Field<Author>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Author {
    full_name: Option<Field<NativeText>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Types {
    pub_type: Vec<Field<String>>,
}
#[derive(Deserialize)]
struct Publisher {
    publisher: Option<Field<NativeText>>,
}
#[derive(Deserialize)]
struct JournalInfo {
    journal: Option<Field<Journal>>,
}
#[derive(Deserialize)]
struct Journal {
    title: Option<Field<NativeText>>,
}
impl Reply for Raw {
    fn check(&self) -> Result<(), BadReply> {
        (!self.result.id.is_empty() && !self.result.source.is_empty())
            .then_some(())
            .ok_or(BadReply)
    }
}

fn record(leg: &Leg<'_>, source: &str, id: &str) -> Result<(Record, ReplyMetadata), RequestError> {
    let endpoint = CORE
        .clone()
        .with_path(format!("/article/{source}/{id}"))
        .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::EuropePmc, None))?;
    let (raw, meta) = leg
        .call(
            &endpoint,
            Input::Params(&[
                ("format", Arg::Text("json")),
                ("resultType", Arg::Text("core")),
            ]),
            biomcp_fetch::Read::<Raw>::json()
                .filter_body(&|body| crate::article_rights::europepmc(leg, body)),
        )
        .map(|received| (received.value, received.meta))?;
    if raw.result.id != id || raw.result.source != source {
        return Err(biomcp_fetch::bad_reply(
            biomcp_types::Source::EuropePmc,
            None,
        ));
    }
    Ok((raw.result, meta))
}
/// Resolve a preprint directly from its checked core metadata record.
pub fn core(
    leg: &Leg<'_>,
    id: &EuropePmcId,
) -> Result<(Mapped<Article>, ReplyMetadata), RequestError> {
    article(leg, "PPR", &id.to_string(), Some(id.clone()))
}

pub(super) fn article(
    leg: &Leg<'_>,
    source: &str,
    id: &str,
    preprint: Option<EuropePmcId>,
) -> Result<(Mapped<Article>, ReplyMetadata), RequestError> {
    let (raw, meta) = record(leg, source, id)?;
    let mut p = Problems {
        source: biomcp_types::Source::EuropePmc,
        record: provenance(id),
        list: Vec::new(),
    };
    let abstract_parts = p
        .field("abstract_parts", raw.abstract_text)
        .filter(|s| !s.trim().is_empty())
        .and_then(|xml| {
            p.optional(
                "abstract_parts",
                Some(fragment(&xml).and_then(|xml| jats::markdown(&xml))),
            )
        })
        .map(|text| AbstractPart { label: None, text })
        .into_iter()
        .collect();
    let authors = p
        .field("authors", raw.author_list)
        .map(|a| a.author)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|a| {
            let a = p.field("authors", Some(a))?;
            p.source_field("authors", a.full_name)
        })
        .collect();
    let types = p
        .field("types", raw.pub_type_list)
        .map(|t| t.pub_type)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|t| p.field("types", Some(t)))
        .filter_map(|t| crate::pubmed::publication_type(&t))
        .collect();
    let publisher = p
        .field("journal", raw.book_or_report_details)
        .and_then(|r| p.source_field("journal", r.publisher));
    let journal = p
        .field("journal", raw.journal_info)
        .and_then(|info| p.field("journal", info.journal))
        .and_then(|journal| p.source_field("journal", journal.title))
        .or(publisher);
    let doi = p.field("doi", raw.doi);
    let text_withheld = withheld(leg, raw.license.as_ref(), preprint.as_ref(), doi.as_ref());
    let identity = biodata::ArticleIdentity::new(
        preprint,
        p.field("pmid", raw.pmid),
        doi,
        p.field("pmcid", raw.pmcid),
        None,
    )
    .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::EuropePmc, None))?;
    let record = biodata::Article {
        book_title: None,
        bookshelf_url: None,
        identity,
        title: p.source_field("title", raw.title),
        journal,
        date: p.field("date", raw.first_publication_date),
        electronic_date: None,
        types,
        unlisted_types: Box::default(),
        authors,
        abstract_parts,
        corrections: Box::default(),
    };
    Ok((
        Mapped {
            refusals: crate::Refusal::None,
            value: Article {
                text_withheld,
                record,
            },
            problems: p.list,
        },
        meta,
    ))
}
fn withheld(
    leg: &Leg<'_>,
    license: Option<&Field<String>>,
    preprint: Option<&EuropePmcId>,
    doi: Option<&Doi>,
) -> Option<biomcp_types::WithheldArticleText> {
    use biomcp_types::ArticleInput;
    let license = license
        .and_then(Field::as_ref)
        .map(|code| pmc_oa::license(code));
    if !leg.disabled_use(biomcp_types::Use::PerRecord)
        || crate::article_rights::permitted(license, true)
    {
        return None;
    }
    preprint
        .cloned()
        .map(ArticleInput::EuropePmc)
        .or_else(|| doi.cloned().map(ArticleInput::Doi))
        .as_ref()
        .map(crate::article_rights::text_withheld)
}

/// Read JATS with the license owned by its core record, rather than inferring license XML.
pub fn read(
    leg: &Leg<'_>,
    id: &EuropePmcId,
) -> Result<Mapped<Option<pmc_oa::Document>>, RequestError> {
    let (raw, _) = record(leg, "PPR", &id.to_string())?;
    let mut p = Problems {
        source: biomcp_types::Source::EuropePmc,
        record: provenance(id),
        list: Vec::new(),
    };
    let malformed_license = matches!(raw.license, Some(Field::Invalid(_)));
    let license = p.field("license", raw.license);
    if malformed_license {
        return Ok(Mapped {
            refusals: crate::Refusal::Refused,
            value: None,
            problems: p.list,
        });
    }
    pmc_oa::permitted(
        leg,
        biomcp_types::Source::EuropePmc,
        pmc_oa::license(license.as_deref().unwrap_or("")),
    )?;
    let endpoint = FULLTEXT
        .clone()
        .with_path(format!("/{id}/fullTextXML"))
        .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::EuropePmc, None))?;
    let mut body = leg
        .call(
            &endpoint,
            Input::Params(&[]),
            biomcp_fetch::Read::<jats::Body>::xml(),
        )?
        .value;
    if body.front.title.is_none() {
        body.front.title = p.source_field("title", raw.title);
    }
    let value = pmc_oa::Document {
        url: Text::new(&format!("{}/{id}/fullTextXML", SPEC.base))
            .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::EuropePmc, None))?,
        license: pmc_oa::license(license.as_deref().unwrap_or("")),
        license_stated: pmc_oa::stated(license.as_deref().unwrap_or("")),
        version: biodata::PmcRecordVersion {
            processing_version: None,
            manuscript: None,
        },
        supplements: Default::default(),
        problems: body
            .problems
            .iter()
            .cloned()
            .map(|mut p| {
                p.source = biomcp_types::Source::EuropePmc;
                p.record = provenance(id);
                p
            })
            .collect(),
        body,
    };
    p.list.extend(value.problems.clone());
    Ok(Mapped {
        refusals: crate::Refusal::None,
        value: Some(value),
        problems: p.list,
    })
}

//! Exact DOI or PMC ID lookup followed by the checked Europe PMC core record.
use super::{Row, core, query, search_rows};
use crate::Mapped;
use crate::raw::Field;
use biodata::{Doi, Pmcid};
use biomcp_fetch::{Leg, ReplyMetadata, RequestError};
use biomcp_types::{Article, ArticleSort, Source};

type Found = Result<Option<(Mapped<Article>, ReplyMetadata)>, RequestError>;

/// Read the core record for a source row whose DOI equals the requested identity.
pub fn by_doi(leg: &Leg<'_>, doi: &Doi) -> Found {
    let term = format!("DOI:{}", query::field(&doi.to_string()));
    by_identity(
        leg,
        &term,
        doi,
        |row| row.doi.as_ref(),
        |card| card.identity.doi() == Some(doi),
    )
}

/// Read the core record for a source row whose PMC ID equals the requested identity.
pub fn by_pmcid(leg: &Leg<'_>, pmcid: &Pmcid) -> Found {
    let term = format!("PMCID:{}", query::field(&pmcid.to_string()));
    by_identity(
        leg,
        &term,
        pmcid,
        |row| row.pmcid.as_ref(),
        |card| card.identity.pmcid().as_ref() == Some(pmcid),
    )
}

/// Open the first row whose field equals the asked ID; the core record must carry it too.
fn by_identity<T: PartialEq>(
    leg: &Leg<'_>,
    term: &str,
    wanted: &T,
    field: impl Fn(&Row) -> Option<&Field<T>>,
    carries: impl Fn(&Article) -> bool,
) -> Found {
    let raw = search_rows(leg, term, ArticleSort::Rank)?;
    let truncated = raw.hit_count > raw.result_list.result.len() as u64;
    let bad_reply = || biomcp_fetch::bad_reply(Source::EuropePmc, None);
    let mut unreadable = false;
    for row in raw.result_list.result {
        let row = row.value().ok_or_else(bad_reply)?;
        match field(&row) {
            Some(Field::Value(found)) if found == wanted => {}
            Some(Field::Invalid(_)) => {
                unreadable = true;
                continue;
            }
            _ => continue,
        }
        let id = row.local_id().map_err(|_| bad_reply())?;
        let (card, metadata) = if row.source == "PPR" {
            core::core(leg, &id)?
        } else {
            core::article(leg, &row.source, &row.id, None)?
        };
        if !carries(&card.value) {
            return Err(bad_reply());
        }
        return Ok(Some((card, metadata)));
    }
    if truncated || unreadable {
        return Err(bad_reply());
    }
    Ok(None)
}

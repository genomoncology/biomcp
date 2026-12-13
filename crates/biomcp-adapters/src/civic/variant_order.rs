//! An allele held by several CIViC profiles pages its single-variant profiles first, so the
//! first page is the variant's own evidence rather than a combined profile's.
use super::{
    GENES,
    variant::{bounds, failure, read},
    variant_raw as raw,
};
use crate::Mapped;
use biodata::Text;
use biomcp_fetch::{BadReply, Input, Leg, Read, Reply, RequestError};
use biomcp_types::{CivicProfileName, Reason, VariantCivic, VariantGet};
use serde::Deserialize;

const QUERY: &str = "query($allele:String!,$after:String){molecularProfiles(alleleRegistryId:$allele,\
    first:50,after:$after){totalCount pageInfo{hasNextPage endCursor} nodes{id name isComplex}}}";

#[derive(Deserialize)]
struct Response {
    data: Data,
    errors: Option<Vec<serde::de::IgnoredAny>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    molecular_profiles: raw::Connection<Profile>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    id: u64,
    name: Option<String>,
    is_complex: Option<bool>,
}
impl Reply for Response {
    fn check(&self) -> Result<(), BadReply> {
        if self
            .errors
            .as_ref()
            .is_some_and(|errors| !errors.is_empty())
        {
            return Err(BadReply);
        }
        self.data.molecular_profiles.check()
    }
}

/// The section page at the query's offset in single-variant-first order. An allele held by
/// at most one profile keeps the plain read; otherwise the reply lists every profile.
pub(super) fn page(
    leg: &Leg<'_>,
    query: &VariantGet,
    allele: &str,
) -> Result<Mapped<VariantCivic>, RequestError> {
    let offset = query.section_offset();
    let first = if offset == 0 {
        let first = read(leg, query, Some(allele), None)?;
        if first.value.total <= 1 {
            return Ok(first);
        }
        Some(first)
    } else {
        None
    };
    let mut cx = crate::mapped::Problems {
        source: biomcp_types::Source::Civic,
        record: None,
        list: Vec::new(),
    };
    let order = listing(leg, allele, &mut cx)?;
    let total = order.len() as u64;
    let mut mapped = match order.get(offset as usize) {
        None => super::variant_map::empty(),
        Some(chosen) => match first {
            Some(first)
                if first
                    .value
                    .profiles
                    .first()
                    .is_some_and(|profile| profile.profile.record.id == chosen.id) =>
            {
                first
            }
            _ => {
                let id = chosen
                    .id
                    .as_str()
                    .parse()
                    .map_err(|_| failure(Reason::BadReply))?;
                read(leg, query, Some(allele), Some(id))?
            }
        },
    };
    let shown = mapped.value.profiles.len();
    mapped.value.total = total;
    mapped.value.page = bounds(offset, shown, total);
    mapped.value.next =
        (u64::from(offset) + 1 < total).then(|| query.at_section_offset(offset + 1));
    mapped.value.allele_profiles = order.into();
    mapped.problems.append(&mut cx.list);
    Ok(mapped)
}

/// Every profile holding the allele: single-variant profiles first, each group in native order.
/// A name that cannot be admitted is reported as a problem on that profile.
fn listing(
    leg: &Leg<'_>,
    allele: &str,
    cx: &mut crate::mapped::Problems,
) -> Result<Vec<CivicProfileName>, RequestError> {
    let mut after: Option<Text> = None;
    let mut rows = Vec::new();
    loop {
        let body = serde_json::json!({
            "query": QUERY,
            "variables": {"allele": allele, "after": after},
        });
        let reply: Response = leg
            .call(
                &GENES,
                Input::json(&[], &body),
                Read::json().cache_if(&|reply: &Response| {
                    reply.data.molecular_profiles.progresses(after.as_ref())
                }),
            )?
            .value;
        let connection = reply.data.molecular_profiles;
        if !connection.progresses(after.as_ref()) {
            return Err(failure(Reason::BadReply));
        }
        for profile in connection.nodes {
            if !raw::id(profile.id) {
                return Err(failure(Reason::BadReply));
            }
            let id = crate::mapped::record(profile.id).ok_or_else(|| failure(Reason::BadReply))?;
            cx.record = Some(id.clone());
            let label = cx.optional(
                "name",
                profile.name.map(|name| crate::mapped::source_text(&name)),
            );
            rows.push({
                let mut record = CivicProfileName::new(id);
                record.label = label;
                record.compound = profile.is_complex;
                record
            });
        }
        if !connection.page_info.has_next_page {
            break;
        }
        after = connection.page_info.end_cursor;
    }
    rows.sort_by_key(|row| row.compound != Some(false));
    Ok(rows)
}

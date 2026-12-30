use super::pairs::{Pair, higher_forms};
use super::parts::PARTS;
use super::{NativeRow, SPEC, identity, level_counts, partners};
use biodata::{DrugId, Text};
use biomcp_fetch::{
    BundleInfo, BundleSet, Fetch, Find, Freshness, KeyKind, Leg, RequestError, RowFormat,
};
use biomcp_types::{
    DrugCard, DrugHeader, DrugInteractions, DrugRecords, DrugSection, Section, Source,
};
use std::marker::PhantomData;
const PAIRS: BundleSet<NativeRow> = BundleSet {
    spec: &SPEC,
    name: "ddinter",
    parts: PARTS,
    format: RowFormat::Csv { banner_lines: 0 },
    fresh: Freshness::Days(7),
    row: PhantomData,
};
/// Synchronize the fifteen validated partitions as one atomic local replacement.
pub fn sync(fetch: &Fetch) -> Result<crate::Mapped<biomcp_types::SyncResult>, RequestError> {
    fetch
        .sync_set(&PAIRS)
        .map(|info| crate::mapped::bundle_sync(SPEC.source, info))
}
/// Discover literal native candidates from stored rows; a read never refreshes them.
pub fn search(leg: &Leg<'_>, query: &str) -> Result<crate::Mapped<Vec<DrugHeader>>, RequestError> {
    let (rows, _) = leg.stored_set_rows(&PAIRS, Find::Words(query))?;
    Ok(super::candidates(rows, query))
}
fn exact(leg: &Leg<'_>, id: &DrugId) -> Result<(Vec<super::PartRow>, BundleInfo), RequestError> {
    let id = id.to_string();
    let (rows, info) = leg.stored_set_rows(&PAIRS, Find::Exact(KeyKind::Id, &id))?;
    Ok((
        rows.into_iter()
            .filter(|r| r.value.id_a() == id || r.value.id_b() == id)
            .collect(),
        info,
    ))
}
fn selected(rows: &[super::PartRow], id: &str) -> (Option<DrugHeader>, crate::Refusal) {
    let found = rows
        .iter()
        .flat_map(|row| identity::identities(&row.value))
        .find(|(key, _)| *key == id);
    match found {
        None => (None, crate::Refusal::None),
        Some((key, name)) => match identity::identity(key, name) {
            Ok(value) => (Some(identity::header(value)), crate::Refusal::None),
            Err(_) => (None, crate::Refusal::Refused),
        },
    }
}
/// Return only the exact selected native identity and available source section.
pub fn card(leg: &Leg<'_>, id: &DrugId) -> Result<crate::Mapped<Option<DrugCard>>, RequestError> {
    let (rows, info) = exact(leg, id)?;
    let problems = rows
        .iter()
        .flat_map(|row| {
            row.value
                .problems(crate::mapped::record(format!("{}:{}", row.part, row.row)))
        })
        .collect();
    let (selected, refusals) = selected(&rows, &id.to_string());
    let value = selected.map(|header| DrugCard {
        header,
        cross_references: Box::default(),
        parents: Box::default(),
        products: Box::default(),
        formulations: Box::default(),
        retrieved: crate::received_date(info.retrieved_at),
        available_sections: vec![DrugSection::Interactions].into(),
        next: Box::default(),
        content_revision: info
            .content_revision
            .as_deref()
            .and_then(|v| Text::new(v).ok()),
        details: biodata::DrugRecordDetails::default(),
    });
    Ok(crate::Mapped {
        refusals,
        value,
        problems,
    })
}
/// What every interactions reply says about the published files.
const LEVELS_ONLY: &str = "DDInter's published files give each listed pair a level and no management or \
    mechanism text. A pair with no row is one these files do not list, which does not show the drugs are safe together.";

/// DDInter identities a partner argument names: an exact DDInter ID, or a complete DDInter name
/// ignoring letter case, alone or followed by one approved salt word.
/// A named identity the row cannot express is a refusal, as in name search.
fn partner_identities(
    leg: &Leg<'_>,
    partner: &str,
    anchor: &DrugHeader,
    selected: &[Pair],
    forms: &mut Vec<biodata::DrugInteractionClaim>,
) -> Result<(Vec<DrugHeader>, crate::Refusal), RequestError> {
    let id = super::raw::valid_id(partner);
    let find = if id {
        Find::Exact(KeyKind::Id, partner)
    } else {
        Find::Words(partner)
    };
    let (mut rows, _) = leg.stored_set_rows(&PAIRS, find)?;
    rows.sort_by(|a, b| (&a.part, a.row).cmp(&(&b.part, b.row)));
    let mut seen = std::collections::BTreeSet::new();
    let mut headers = Vec::new();
    let mut refusals = crate::Refusal::None;
    for row in &rows {
        for (key, name) in identity::identities(&row.value) {
            let named = if id {
                key == partner
            } else {
                name.is_some_and(|name| biomcp_types::DrugNameMatch::generic_name(name, partner))
            };
            if named && seen.insert(key.to_owned()) {
                match identity::identity(key, name) {
                    Ok(value) => headers.push(identity::header(value)),
                    Err(_) => refusals = crate::Refusal::Refused,
                }
            }
        }
    }
    // The two native lookups already contain both sides' pairs. Check the
    // complete lists before filtering or paging, without widening the result.
    for other in &headers {
        let id = other.id.to_string();
        let current = selected
            .iter()
            .find(|p| p.partner_id() == id)
            .and_then(Pair::level);
        // One partner spelling can match both a base and its salt. Compare
        // each ID against its own level, even when only the salt has a row.
        let matching = rows
            .extract_if(.., |r| r.value.id_a() == id || r.value.id_b() == id)
            .collect();
        higher_forms(forms, selected, other, current)
            .and_then(|()| higher_forms(forms, &partners(matching, &id), anchor, current))
            .map_err(|_| biomcp_fetch::CacheError::Limit)?;
    }
    Ok((headers, refusals))
}

/// Page exact native partners, preserving the source order and every duplicate origin; a partner
/// keeps only the pairs with the DDInter identities it names.
pub fn interactions(
    leg: &Leg<'_>,
    id: &DrugId,
    partner: Option<&str>,
    limit: u32,
    offset: u32,
) -> Result<crate::Mapped<Option<DrugInteractions>>, RequestError> {
    interactions_with_forms(leg, id, partner, limit, offset, &mut Vec::new())
}

/// Read the same page and retain separate warnings about higher levels on other forms.
pub fn interactions_with_forms(
    leg: &Leg<'_>,
    id: &DrugId,
    partner: Option<&str>,
    limit: u32,
    offset: u32,
    forms: &mut Vec<biodata::DrugInteractionClaim>,
) -> Result<crate::Mapped<Option<DrugInteractions>>, RequestError> {
    let (rows, info) = exact(leg, id)?;
    let (selected, mut refusals) = selected(&rows, &id.to_string());
    let Some(identity) = selected else {
        return Ok(crate::Mapped {
            refusals,
            value: None,
            problems: Vec::new(),
        });
    };
    let mut pairs = partners(rows, &id.to_string());
    let mut named = Vec::new();
    let mut hint = String::from(LEVELS_ONLY);
    if let Some(partner) = partner {
        let (found, refused) = partner_identities(leg, partner, &identity, &pairs, forms)?;
        refusals.include(refused);
        named = found;
        pairs.retain(|pair| named.iter().any(|h| h.id.to_string() == pair.partner_id()));
        if named.is_empty() && refused == crate::Refusal::Refused {
            hint = format!(
                "DDInter's entry for \"{partner}\" was refused because its identity could not be read, \
                 so this reply cannot say whether the files list the pair. {LEVELS_ONLY}"
            );
        } else if named.is_empty() {
            hint = format!(
                "DDInter's files name no drug \"{partner}\", so this reply cannot say whether they list the pair; \
                 search drug with --source ddinter shows the names they use. {LEVELS_ONLY}"
            );
        }
    }
    let total = pairs.len() as u64;
    let levels = level_counts(&pairs);
    let mut problems = Vec::new();
    let records = pairs
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .map(|pair| {
            let mapped = pair.claim()?;
            refusals.include(mapped.refusals);
            problems.extend(mapped.problems);
            Ok::<_, biodata::Error>(mapped.value)
        })
        .collect::<Result<Box<[_]>, _>>()
        .map_err(|_| biomcp_fetch::CacheError::Limit)?;
    Ok(crate::Mapped {
        refusals,
        problems,
        value: Some(DrugInteractions {
            identity,
            interactions: Section::Data {
                source: Source::Ddinter,
                data: DrugRecords {
                    records,
                    offset,
                    total: Some(total),
                    truncated: None,
                    release: biodata::SourceRelease::default(),
                    content_revision: info
                        .content_revision
                        .as_deref()
                        .map(Text::new)
                        .transpose()
                        .map_err(|_| biomcp_fetch::CacheError::Limit)?,
                    retrieved: crate::received_date(info.retrieved_at),
                },
            },
            partners: named.into(),
            hint: Some(Text::new(&hint).map_err(|_| biomcp_fetch::CacheError::Limit)?),
            levels,
        }),
    })
}

/// Inspect this source's validated local catalog without reading rows or synchronizing.
pub(crate) fn bundle_state(leg: &Leg<'_>) -> Result<biomcp_types::LocalBundleState, RequestError> {
    PAIRS.state(leg)
}

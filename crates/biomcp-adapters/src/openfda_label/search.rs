//! Literal indication and mechanism search and unfielded recovery of labels without harmonized names.
//! Native application numbers remain exact, separate from brand or ingredient identity.
//! Publisher fields: <https://open.fda.gov/apis/drug/label/searchable-fields/>.
use super::{Page, literal, page};
use crate::openfda::{NamePageError, PageAgreement};
use biodata::{DrugId, Text};
use biomcp_fetch::{Leg, RequestError};
mod expanded;
mod names;
pub use expanded::{NameGroup, NameStep, search_expanded};

/// The native discovery result and the recovery step attempted.
#[derive(Debug)]
pub struct Search {
    /// Candidate page or source failure.
    pub page: Result<Page, RequestError>,
    /// Native label-text selector when discovery passed the name fields.
    pub free_text: Option<Text>,
}
/// Discover applications or names, then indication wording, then other label text.
pub fn search(leg: &Leg<'_>, name: &biomcp_types::SearchName, limit: u32, offset: u32) -> Search {
    let mut free_text = None;
    let page = super::with_empty_date(
        leg,
        discover(leg, name.text(), limit, offset, &mut free_text, None),
    );
    Search { page, free_text }
}
/// The selector that narrows every request of one search: the label's own indication and
/// mechanism wording, each a literal phrase, and its application types by number prefix.
pub fn scope(query: &biomcp_types::DrugSearch) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(indication) = query.indication() {
        parts.push(format!(
            "indications_and_usage:{}",
            literal(indication.as_str())
        ));
    }
    if let Some(mechanism) = query.mechanism_of_action() {
        parts.push(format!(
            "mechanism_of_action:{}",
            literal(mechanism.as_str())
        ));
    }
    if !query.application_type().is_empty() {
        let types: Vec<String> = query
            .application_type()
            .iter()
            .map(|kind| format!("{}*", kind.prefix()))
            .collect();
        parts.push(format!(
            "openfda.application_number:({})",
            types.join(" OR ")
        ));
    }
    (!parts.is_empty()).then(|| parts.join(" AND "))
}
/// Search within a scope, optionally constrained by a name.
pub fn search_scoped(
    leg: &Leg<'_>,
    scope: &str,
    name: Option<&biomcp_types::SearchName>,
    limit: u32,
    offset: u32,
) -> Search {
    let mut free_text = None;
    let page = match name {
        Some(name) => discover(leg, name.text(), limit, offset, &mut free_text, Some(scope)),
        None => candidates(leg, scope, limit, offset),
    };
    Search {
        page: super::with_empty_date(leg, page),
        free_text,
    }
}
/// Labels per name page; openFDA's largest page.
const NAME_PAGE: u32 = 50;
/// Read every native word-search page for strict complete-name and approved single-term get
/// matching, in source order. The first page gives openFDA's total; the rest overlap within
/// openFDA's pacing, since one name can match hundreds of labels and each page takes about a
/// second to arrive (0871).
pub fn search_names(leg: &Leg<'_>, name: &Text) -> Result<Vec<Page>, NamePageError> {
    name_pages(leg, &name_words(name))
}
/// The same word search as [`search_names`], narrowed to labels that carry one native heading,
/// so a get can say how many labels under a name hold a section its chosen label lacks.
pub fn search_names_carrying(
    leg: &Leg<'_>,
    name: &Text,
    heading: &str,
) -> Result<Vec<Page>, NamePageError> {
    if !super::HEADINGS.contains(&heading) {
        return Err(NamePageError::Request(biomcp_fetch::bad_reply(
            biomcp_types::Source::OpenfdaLabel,
            None,
        )));
    }
    name_pages(
        leg,
        &format!("({}) AND _exists_:{heading}", name_words(name)),
    )
}
fn name_words(name: &Text) -> String {
    let name = literal(name.as_str());
    format!("openfda.brand_name:{name} OR openfda.generic_name:{name}")
}
fn name_pages(leg: &Leg<'_>, selector: &str) -> Result<Vec<Page>, NamePageError> {
    let first = choice_fields(page(leg, selector, NAME_PAGE, 0, None)?);
    let mut agreement = PageAgreement::default();
    check_name_page(&mut agreement, &first).map_err(NamePageError::Gap)?;
    let Some(next) = first.window.next_offset() else {
        return Ok(vec![first]);
    };
    let total = first.window.total().unwrap_or_default();
    let offsets: Vec<u32> = (next..)
        .step_by(NAME_PAGE as usize)
        .take_while(|offset| u64::from(*offset) < total)
        .collect();
    let mut pages = vec![first];
    for found in leg.batch(&offsets, |child, offset| {
        page(child, selector, NAME_PAGE, *offset, None).map(choice_fields)
    }) {
        let found = found?;
        check_name_page(&mut agreement, &found).map_err(NamePageError::Gap)?;
        pages.push(found);
    }
    Ok(pages)
}
fn check_name_page(agreement: &mut PageAgreement, page: &Page) -> Result<(), &'static str> {
    let total = page.window.total().unwrap_or_default();
    let gap = agreement.metadata_gap(total, page.updated).or_else(|| {
        page.window
            .rows
            .iter()
            .any(|row| agreement.repeated(&row.0.id))
            .then_some("openFDA returned repeated label record IDs.")
    });
    gap.map_or(Ok(()), Err)
}
/// Look for a known proprietary and proper name together in an unharmonized label's own
/// product data field. Require both complete names at the start of that field.
pub fn search_product(leg: &Leg<'_>, brand: &str, proper: &str) -> Result<Page, RequestError> {
    let selector = format!(
        "spl_product_data_elements:{} AND spl_product_data_elements:{}",
        literal(brand),
        literal(proper),
    );
    let mut found = page(leg, &selector, NAME_PAGE, 0, None)?;
    let names = brand.split_whitespace().chain(proper.split_whitespace());
    let unpaged = found.window.next_offset().is_none();
    found.window.rows.retain(|record| {
        unpaged
            && record.0.openfda.brand_name.is_none()
            && record.0.openfda.generic_name.is_none()
            && record
                .0
                .parts("spl_product_data_elements")
                .is_some_and(|parts| {
                    parts.iter().any(|part| {
                        let mut words = part.split_whitespace();
                        names.clone().all(|name| {
                            words
                                .next()
                                .is_some_and(|word| word.eq_ignore_ascii_case(name))
                        })
                    })
                })
    });
    Ok(choice_fields(found))
}
/// Labels whose `openfda` names are empty and whose own product data begins with the brand,
/// newest first (1568). A brand mentioned later in that field is another product's label. The
/// match is by name alone, so it never says whose label one is.
pub fn search_untagged(leg: &Leg<'_>, brand: &Text) -> Result<Page, RequestError> {
    let selector = format!(
        "spl_product_data_elements:{} AND NOT _exists_:openfda.brand_name AND NOT \
         _exists_:openfda.generic_name",
        literal(brand.as_str())
    );
    let mut found = page(leg, &selector, NAME_PAGE, 0, None)?;
    let asked: Vec<&str> = brand.as_str().split_whitespace().collect();
    found.window.rows.retain(|record| {
        record.0.openfda.brand_name.is_none()
            && record.0.openfda.generic_name.is_none()
            && record
                .0
                .parts("spl_product_data_elements")
                .is_some_and(|parts| {
                    parts.iter().any(|part| {
                        let words: Vec<&str> = part.split_whitespace().take(asked.len()).collect();
                        biomcp_types::DrugNameMatch::same_identity(&words.join(" "), brand.as_str())
                    })
                })
    });
    Ok(choice_fields(found))
}
/// A name lookup holds every page until it chooses a label, and a live page of whole labels may
/// reach the 32 MiB page bound. Choosing reads names and identity only, so the sections go as
/// each page arrives: eight metformin lookups at once over live-sized pages (54 MB per lookup)
/// peaked at 733 MiB while every page stayed whole.
fn choice_fields(mut page: Page) -> Page {
    choice_sections(&mut page.window.rows);
    page
}
fn choice_sections(rows: &mut [super::Record]) {
    for row in rows {
        row.0.sections.clear();
    }
}
fn discover(
    leg: &Leg<'_>,
    name: &Text,
    limit: u32,
    offset: u32,
    free_text: &mut Option<Text>,
    indication: Option<&str>,
) -> Result<Page, RequestError> {
    let scoped = |selector: String| match indication {
        Some(indication) => format!("({selector}) AND {indication}"),
        None => selector,
    };
    if !(1..=50).contains(&limit) {
        return Err(biomcp_fetch::bad_reply(
            biomcp_types::Source::OpenfdaLabel,
            Some(200),
        ));
    }
    if name
        .as_str()
        .parse::<DrugId>()
        .is_ok_and(|id| biomcp_types::DrugSource::Drugsfda.accepts(&id))
    {
        let found = candidates(
            leg,
            &scoped(format!(
                "openfda.application_number.exact:{}",
                literal(name.as_str())
            )),
            limit,
            offset,
        )?;
        return Ok(found);
    }
    let words = {
        let name = literal(name.as_str());
        format!("openfda.brand_name:{name} OR openfda.generic_name:{name}")
    };
    let found = names::union(
        leg,
        &scoped(names::exact(name.as_str())),
        &scoped(words),
        limit,
        offset,
    )?;
    // Select by native total so exhausted pages never broaden the query.
    if found.window.total().is_some_and(|total| total > 0) {
        return Ok(found);
    }
    let selector = scoped(format!("indications_and_usage:{}", literal(name.as_str())));
    let found = candidates(leg, &selector, limit, offset)?;
    if found.window.total().is_some_and(|total| total > 0) {
        *free_text =
            Some(selector.parse().map_err(|_| {
                biomcp_fetch::bad_reply(biomcp_types::Source::OpenfdaLabel, Some(200))
            })?);
        return Ok(found);
    }
    let selector = scoped(literal(name.as_str()));
    *free_text = Some(
        selector
            .parse()
            .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::OpenfdaLabel, Some(200)))?,
    );
    // The publisher searched label text, so a matching passage need not name
    // this product. Preserve its candidates and mark exact name matches separately.
    candidates(leg, &selector, limit, offset)
}

fn candidates(
    leg: &Leg<'_>,
    selector: &str,
    limit: u32,
    offset: u32,
) -> Result<Page, RequestError> {
    page(leg, selector, limit, offset, None)
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;

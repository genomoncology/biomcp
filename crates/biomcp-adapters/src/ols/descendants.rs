//! Checked MONDO is-a descendants used to select native curation rows.
use super::{SPEC, raw};
use biodata::Curie;
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Read, Reply, RequestError, bad_reply};
use biomcp_types::{DiseaseId, DiseaseOntology, NumericDiseaseId, Source};
use serde::Deserialize;
use std::collections::BTreeSet;

/// OLS serves at most 50 terms a page and 20 by default.
const PAGE_SIZE: u64 = 50;

/// Most descendants one read expands: four pages. OLS takes about a second a page, and four fit
/// the hierarchy share of the read budget. Broader terms, such as "epilepsy" or "cancer", would
/// otherwise run out of budget while paging, then expand on a later run once pages were cached.
pub const MAX_DESCENDANTS: u64 = 200;

/// The root and all descendant identifiers reported by MONDO through OLS.
#[derive(Debug)]
pub struct Descendants {
    /// The MONDO concept used for the lookup.
    pub root: Curie,
    /// Descendant CURIEs folded to the case used by the bundle index.
    /// Empty when `total` exceeds [`MAX_DESCENDANTS`].
    pub ids: BTreeSet<String>,
    /// Descendant count OLS reports for the root.
    pub total: u64,
}

/// Outcome of resolving a disease and checking its MONDO descendants.
#[derive(Debug)]
pub enum DescendantLookup {
    /// One resolved disease with a checked hierarchy or an explicit count over the cap.
    Checked(Descendants),
    /// The name search matched multiple MONDO identifiers in publisher order.
    Ambiguous(Vec<Curie>),
    /// The input could not be resolved to a MONDO concept.
    NoMondo,
}

/// Read the complete descendant set for a MONDO ID or an unambiguous exact label.
pub fn descendants(leg: &Leg<'_>, id: &DiseaseId) -> Result<DescendantLookup, RequestError> {
    crate::disease_sources::components::ontology(leg, DiseaseOntology::Mondo)?;
    let root = match id {
        DiseaseId::Concept(id) => match NumericDiseaseId::parse(id.as_str()) {
            Some(NumericDiseaseId::Mondo(code)) => format!("MONDO:{code}")
                .parse::<Curie>()
                .map_err(|_| bad_reply(Source::Ols, None))?,
            _ => return Ok(DescendantLookup::NoMondo),
        },
        DiseaseId::CurationName(name) => {
            let (candidates, exact) = exact_labels(leg, name.as_str())?;
            match candidates.as_slice() {
                [id] if exact => id.clone(),
                [] | [_] => return Ok(DescendantLookup::NoMondo),
                _ => return Ok(DescendantLookup::Ambiguous(candidates)),
            }
        }
        DiseaseId::SeerSite(_) => return Ok(DescendantLookup::NoMondo),
    };
    let (ids, total) = pages(leg, root.as_str())?;
    Ok(DescendantLookup::Checked(Descendants { root, ids, total }))
}

fn exact_labels(leg: &Leg<'_>, label: &str) -> Result<(Vec<Curie>, bool), RequestError> {
    let endpoint = SPEC.get("/api/search").fresh(Freshness::Days(1));
    let mut candidates = Vec::new();
    let mut seen = BTreeSet::new();
    let mut total = None;
    let mut exact = false;
    let mut offset = 0;
    loop {
        let mut params = vec![
            ("q", Arg::Text(label)),
            ("ontology", Arg::Text("mondo")),
            ("exact", Arg::Text("true")),
            ("rows", Arg::Num(PAGE_SIZE)),
        ];
        if offset > 0 {
            params.push(("start", Arg::Num(offset)));
        }
        let page = leg
            .call(
                &endpoint,
                Input::Params(&params),
                Read::<raw::Search>::json().check(&|reply| {
                    let page = &reply.response;
                    if u64::from(page.start) != offset
                        || total.is_some_and(|total| total != page.total)
                        || page.docs.len() as u64
                            != page.total.saturating_sub(offset).min(PAGE_SIZE)
                    {
                        return Err(BadReply);
                    }
                    Ok(())
                }),
            )?
            .value
            .response;
        total = Some(page.total);
        offset += page.docs.len() as u64;
        for hit in page.docs {
            if let Some(id) = active_mondo(&hit)
                && seen.insert(id.as_str().to_ascii_lowercase())
            {
                exact |= hit
                    .label
                    .as_ref()
                    .and_then(crate::raw::Field::as_ref)
                    .is_some_and(|value| value.as_str().eq_ignore_ascii_case(label));
                candidates.push(id);
            }
        }
        if offset >= page.total {
            return Ok((candidates, exact));
        }
    }
}

fn active_mondo(hit: &raw::Hit) -> Option<Curie> {
    if hit.ontology_name != "mondo"
        || hit.is_obsolete.as_ref().and_then(crate::raw::Field::as_ref) == Some(&true)
    {
        return None;
    }
    hit.obo_id
        .as_ref()
        .and_then(crate::raw::Field::as_ref)
        .filter(|id| {
            matches!(
                NumericDiseaseId::parse(id.as_str()),
                Some(NumericDiseaseId::Mondo(_))
            )
        })
        .cloned()
}

fn pages(leg: &Leg<'_>, root: &str) -> Result<(BTreeSet<String>, u64), RequestError> {
    let endpoint = SPEC
        .get("/api/ontologies/mondo/descendants")
        .fresh(Freshness::Days(1));
    let mut ids = BTreeSet::new();
    let mut first: Option<Page> = None;
    for number in 0.. {
        let reply = leg
            .call(
                &endpoint,
                Input::Params(&[
                    ("obo_id", Arg::Text(root)),
                    ("page", Arg::Num(number)),
                    ("size", Arg::Num(PAGE_SIZE)),
                ]),
                Read::<ReplyPage>::json().check(&|reply| {
                    if reply.page.number != number
                        || first.is_some_and(|page| !page.same_window(reply.page))
                        || reply
                            .terms()
                            .iter()
                            .any(|term| term.obo_id.as_str().eq_ignore_ascii_case(root))
                    {
                        return Err(BadReply);
                    }
                    Ok(())
                }),
            )?
            .value;
        let page = reply.page;
        first.get_or_insert(page);
        if page.total_elements > MAX_DESCENDANTS {
            return Ok((BTreeSet::new(), page.total_elements));
        }
        for term in reply
            .embedded
            .into_iter()
            .flat_map(|embedded| embedded.terms)
        {
            if !ids.insert(term.obo_id.as_str().to_ascii_lowercase()) {
                return Err(bad_reply(Source::Ols, None));
            }
        }
        if number + 1 >= page.total_pages {
            break;
        }
    }
    Ok((ids, first.map_or(0, |page| page.total_elements)))
}

#[derive(Deserialize)]
struct ReplyPage {
    #[serde(rename = "_embedded")]
    embedded: Option<Embedded>,
    page: Page,
}

#[derive(Deserialize)]
struct Embedded {
    terms: Vec<Term>,
}

#[derive(Deserialize)]
struct Term {
    obo_id: Curie,
    ontology_name: String,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    number: u64,
    size: u64,
    total_pages: u64,
    total_elements: u64,
}

impl Page {
    fn same_window(self, other: Self) -> bool {
        self.size == other.size
            && self.total_pages == other.total_pages
            && self.total_elements == other.total_elements
    }
}

impl ReplyPage {
    fn terms(&self) -> &[Term] {
        self.embedded.as_ref().map_or(&[], |reply| &reply.terms)
    }
}

impl Reply for ReplyPage {
    fn check(&self) -> Result<(), BadReply> {
        let page = self.page;
        let terms = self.terms();
        if page.size != PAGE_SIZE
            || page.total_pages != page.total_elements.div_ceil(page.size)
            || (page.total_pages != 0 && page.number >= page.total_pages)
            || terms.len() as u64
                != page.size.min(
                    page.total_elements
                        .saturating_sub(page.number.saturating_mul(page.size)),
                )
            || terms.iter().any(|term| term.ontology_name != "mondo")
        {
            return Err(BadReply);
        }
        Ok(())
    }
}

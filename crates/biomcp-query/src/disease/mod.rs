//! Source-owned disease facts without identity choice or cross-provider fallback.
mod epidemiology;
mod hpo;
/// Source-native Monarch association pages.
pub(crate) mod monarch;
/// MyDisease exact annotation outcomes.
pub(crate) mod mydisease;
mod name_listing;
mod name_search;
mod named;
mod obsolete;
/// OLS source-owned identity and discovery outcomes.
pub(crate) mod ols;
/// Orphanet epidemiology through stated Orphanet links.
pub(crate) mod orphadata;
mod page;
/// Native SEER site and statistics pages.
pub(crate) mod seer;
mod validity;
mod validity_classification;
use crate::{Ctx, Outcome};
use biomcp_types::{DiseaseGet, DiseaseSearch, DiseaseSource};
/// Discover one page from the explicitly selected source.
pub(crate) fn search(cx: &Ctx<'_>, query: &DiseaseSearch) -> Outcome {
    if let Some((tag, terms)) = query.hpo() {
        return hpo::search(cx, query, tag, terms);
    }
    match query.source() {
        biomcp_types::DiseaseSource::Seer => seer::search(cx, query),
        _ => ols::search(cx, query),
    }
}
/// Read one exact concept or selected source page.
pub(crate) fn get(cx: &Ctx<'_>, query: &DiseaseGet) -> Outcome {
    if let Some(sources) = query.validity_sources() {
        return validity::get(cx, query, sources);
    }
    match (query.id(), query.source()) {
        (biomcp_types::DiseaseId::Concept(id), DiseaseSource::MyDisease) => {
            mydisease::get(cx, query, id)
        }
        (biomcp_types::DiseaseId::Concept(id), DiseaseSource::Monarch) => {
            monarch::get(cx, query, id)
        }
        (biomcp_types::DiseaseId::Concept(id), DiseaseSource::Orphadata) => {
            orphadata::get(cx, query, id)
        }
        (biomcp_types::DiseaseId::Name(name), _) => named::get(cx, query, name),
        (biomcp_types::DiseaseId::SeerSite(id), biomcp_types::DiseaseSource::Seer) => {
            seer::get(cx, query, id)
        }
        _ => ols::get(cx, query),
    }
}

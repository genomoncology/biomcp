//! One page of an OLS name search: the terms named exactly as typed lead OLS's own listing, and
//! a name the selected ontology lacks is answered from the other ontologies or not at all.
use super::name_listing::Listing;
use super::ols::{disambiguate, search_notice};
use super::page::{page_info, run};
use crate::Outcome;
use biomcp_adapters::ols;
use biomcp_types::{
    ComponentLabel, DiseaseGet, DiseaseHeader, DiseaseOntology, DiseaseSearch, NumericDiseaseId,
    Paged, QueryInvalid, ReplyData, Request, Source, SourceOutcome, StepKind, canonical_disease_id,
};

/// The rows one page shows, the total they are a page of, and where the next page starts.
struct Shown {
    items: Vec<DiseaseHeader>,
    total: u64,
    next: Option<u32>,
}

/// The terms of the selected ontology named exactly as typed, which lead the list.
pub(super) fn lead(query: &DiseaseSearch, named: &ols::NamedTerms) -> Vec<DiseaseHeader> {
    named
        .rows
        .value
        .iter()
        .filter(|row| Some(row.ontology) == query.ontology())
        .cloned()
        .collect()
}

/// Fill the reply from the exact-name terms and the page read from OLS's listing.
pub(super) fn apply(
    out: &mut Outcome,
    source: &mut SourceOutcome,
    query: &DiseaseSearch,
    named: ols::NamedTerms,
    listing: Listing,
    can_get: bool,
) {
    out.include_refusals(named.rows.refusals);
    out.problems.extend(named.rows.problems);
    let (lead, other): (Vec<_>, Vec<_>) = named
        .rows
        .value
        .into_iter()
        .partition(|row| Some(row.ontology) == query.ontology());
    let unmatched_name = lead.is_empty() && listing.native_total == 0;
    let shown = if unmatched_name {
        elsewhere(other.clone(), query)
    } else {
        Shown {
            items: listing.items,
            total: listing.total,
            next: listing.next,
        }
    };
    shown_rows(out, source, &shown.items, listing.problems);
    if listing.received && query.ontology() == Some(DiseaseOntology::Mondo) {
        source.notices.push(search_notice(
            "MONDO results can include non-human terms. The source labels retain any stated species.".into(),
        ));
    }
    spelling_notice(source, query);
    if unmatched_name {
        let message = unmatched(out, query, &named.ontologies, &other, can_get);
        source.notices.push(search_notice(message));
    }
    disambiguate(out, &shown.items);
    if let Some((start, rows, received)) = listing.short {
        crate::status::native_page(
            out,
            Source::Ols,
            start,
            rows,
            Some(listing.native_total),
            received,
        );
    }
    if let Some(next) = shown.next {
        out.next.push(crate::next::Step::new(
            StepKind::Page,
            &[Source::Ols],
            run(Request::SearchDisease(query.at_offset(next))),
        ));
    }
    out.page = Some(page_info(
        query.offset(),
        shown.items.len() as u32,
        shown.total,
    ));
    if let ReplyData::DiseasePage {
        body: Some(body), ..
    } = &mut out.body
    {
        body.components = components(query, &shown.items);
        body.items = shown.items.into();
    }
}

/// A later page reads OLS rows that earlier pages showed, so only the shown rows' refusals and
/// field problems belong to this reply.
fn shown_rows(
    out: &mut Outcome,
    source: &mut SourceOutcome,
    items: &[DiseaseHeader],
    problems: Vec<biomcp_types::Problem>,
) {
    let missing = items.iter().filter(|row| row.concept.id.is_none()).count();
    let ids: Vec<String> = items
        .iter()
        .filter_map(|row| row.concept.id.as_ref().map(ToString::to_string))
        .collect();
    out.problems.extend(problems.into_iter().filter(|problem| {
        problem.record.as_ref().map_or(missing > 0, |record| {
            ids.iter().any(|id| id.as_str() == record.as_str())
        })
    }));
    if missing > 0 {
        out.include_refusals(biomcp_adapters::Refusal::Refused);
        let noun = if missing == 1 { "row" } else { "rows" };
        source.notices.push(search_notice(format!(
            "OLS returned {missing} {noun} without a usable identifier on this page."
        )));
    }
}

/// The terms of the selected ontology and of every other ontology a shown row comes from.
fn components(query: &DiseaseSearch, items: &[DiseaseHeader]) -> Box<[ComponentLabel]> {
    let mut ontologies: Vec<_> = query.ontology().into_iter().collect();
    for row in items {
        if !ontologies.contains(&row.ontology) {
            ontologies.push(row.ontology);
        }
    }
    ontologies
        .into_iter()
        .flat_map(|ontology| ols::components(ontology).unwrap_or_default().into_vec())
        .collect()
}

/// The selected ontology has no term for the name: page through the other ontologies' terms
/// that carry exactly this name.
fn elsewhere(other: Vec<DiseaseHeader>, query: &DiseaseSearch) -> Shown {
    let total = other.len() as u64;
    let items: Vec<_> = other
        .into_iter()
        .skip(query.offset() as usize)
        .take(query.limit() as usize)
        .collect();
    let next = query.offset().saturating_add(items.len() as u32);
    Shown {
        next: Some(next).filter(|next| !items.is_empty() && u64::from(*next) < total),
        items,
        total,
    }
}

fn spelling_notice(source: &mut SourceOutcome, query: &DiseaseSearch) {
    let Some(text) = query.text() else {
        return;
    };
    let typed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let plain = ols::plain_name(text);
    if plain != typed {
        source.notices.push(search_notice(format!(
            "Searched OLS for \"{plain}\" in place of \"{typed}\": a possessive ending or curly \
             apostrophe is set aside, so each spelling of a name gets the same terms. A term named \
             exactly as typed is still listed first."
        )));
    }
}

/// A disease ID from another vocabulary (such as OMIM or Orphanet) that `get disease` resolves.
fn external_disease_id(query: &DiseaseSearch) -> Option<String> {
    let text = query.text()?.trim();
    match NumericDiseaseId::parse(text)? {
        NumericDiseaseId::Omim(_) | NumericDiseaseId::Orpha(_) => Some(canonical_disease_id(text)),
        NumericDiseaseId::Mondo(_) | NumericDiseaseId::Doid(_) => None,
    }
}

/// Start with one sign. Monarch searches literal terms, not a list of descriptions.
fn offer_phenotype(out: &mut Outcome, text: &str) {
    let Some(sign) = text
        .split([',', ';'])
        .map(str::trim)
        .find(|part| !part.is_empty())
    else {
        return;
    };
    if let Some(search) = crate::next::checked(
        biomcp_types::PhenotypeSearch::from_text(sign),
        Source::Monarch,
        &mut out.problems,
    ) {
        out.next.push(crate::next::Step::new(
            StepKind::Configure,
            &[Source::Monarch],
            run(Request::SearchPhenotype(search)),
        ));
    }
}

fn offer_external_get(out: &mut Outcome, id: &str) -> bool {
    let Some(get) = crate::next::checked(
        id.parse()
            .map_err(|_| QueryInvalid::new(&["id"]))
            .and_then(DiseaseGet::from_id),
        Source::Ols,
        &mut out.problems,
    ) else {
        return false;
    };
    out.next.push(crate::next::Step::new(
        StepKind::Disambiguate,
        &[Source::MyDisease],
        run(Request::GetDisease(get)),
    ));
    true
}

/// Say that the selected ontology has no term for the name, and what the rows are instead.
fn unmatched(
    out: &mut Outcome,
    query: &DiseaseSearch,
    asked: &[DiseaseOntology],
    other: &[DiseaseHeader],
    can_get: bool,
) -> String {
    let upper = |ontology: &DiseaseOntology| ontology.as_str().to_uppercase();
    let rule = "Disease search matches term names, synonyms and IDs, not description text.";
    let (Some(text), Some(ontology)) = (query.text(), query.ontology()) else {
        return rule.into();
    };
    let name = ols::plain_name(text);
    if other.is_empty() {
        let all = series(asked.iter().map(upper).collect(), "or");
        if let Some(id) = external_disease_id(query) {
            if can_get && offer_external_get(out, &id) {
                return format!(
                    "No term in {all} has ID \"{id}\": OLS disease search indexes {all} terms. \
                     Follow the next step to look up {id} directly."
                );
            }
            return format!(
                "No term in {all} has ID \"{id}\": OLS disease search indexes {all} terms."
            );
        }
        let mut message = format!(
            "No disease concept matched \"{name}\": no term in {all} has that name, synonym or \
             ID. {rule}"
        );
        if text.trim().parse::<biodata::Curie>().is_err() {
            message.push_str(
                " For signs or symptoms, use search phenotype TEXT for each sign to get HPO IDs, \
                 then search disease --source hpo --phenotype HP:… --phenotype HP:… for diseases \
                 annotated with all of them and their genes.",
            );
            offer_phenotype(out, text);
        }
        return message;
    }
    let selected = upper(&ontology);
    let mut found: Vec<_> = other.iter().map(|row| upper(&row.ontology)).collect();
    found.dedup();
    let found = series(found, "and");
    format!(
        "{selected} has no term for \"{name}\". These rows are the terms with exactly that name \
         in {found}; each row names its ontology. {rule}"
    )
}

/// "A", "A or B", "A, B or C".
fn series(mut names: Vec<String>, joiner: &str) -> String {
    let Some(last) = names.pop() else {
        return String::new();
    };
    if names.is_empty() {
        last
    } else {
        format!("{} {joiner} {last}", names.join(", "))
    }
}

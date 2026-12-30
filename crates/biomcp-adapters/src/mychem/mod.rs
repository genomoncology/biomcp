//! Canonical MYCHEM source declaration.
use biomcp_fetch::Read;
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::Source;
use std::time::Duration;
/// Publisher policy shared by health, request admission and response outcomes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Mychem,
    base: "https://mychem.info/v1",
    terms: Terms {
        name: crate::drug_sources::MYCHEM_TERMS.name,
        url: crate::drug_sources::MYCHEM_TERMS.url,
        usage: crate::drug_sources::MYCHEM_TERMS.usage,
    },
    quota: &crate::quotas::BIOTHINGS,
    key: KeyUse::None,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
mod by_key;
mod chembl_names;
mod kinds;
mod links;
mod map;
mod name_hits;
mod name_record;
mod names;
mod normalize;
mod raw;
mod record;
use biomcp_fetch::{Arg, Endpoint, Freshness, Leg, PathSegment, RequestError};
use biomcp_types::{DrugCard, DrugPage};
pub use chembl_names::{ChemblNames, ChemblRecord, chembl_names};
pub use name_hits::{NameHit, NameHits, search_names};
pub use name_record::NameRecord;
use name_record::{NamePageEvidence, NameRow};
pub use record::{DEFAULT_COMPONENTS, to_drug};
/// Reviewed identity fields, excluding every unapproved source component.
pub const SEARCH_FIELDS: &str = "drugbank.id,drugbank.name,chembl.molecule_chembl_id,chembl.pref_name,chembl.molecule_type,\
                    gtopdb.ligand_id,gtopdb.name,gtopdb.type,unii.unii,unii.display_name,unii.ingredient_type,ndc.product_id,\
                    ndc.productndc,ndc.producttypename,ndc.nonproprietaryname,ndc.proprietaryname";
const CARD_FIELDS: &str = concat!(
    "drugbank.id,drugbank.name,chembl.molecule_chembl_id,chembl.pref_name,chembl.molecule_type,gtopdb.ligand_id,gtopdb.name,\
                    gtopdb.type,unii.unii,unii.display_name,unii.ingredient_type,ndc.product_id,ndc.productndc,ndc.producttypename,\
                    ndc.nonproprietaryname,ndc.proprietaryname",
    ",drugbank.synonyms,chembl.atc_classifications,chembl.molecule_hierarchy,chembl.molecule_synonyms,drugcentral.id,drugcentral.synonyms,drugcentral.xrefs,\
                    gtopdb.synonyms,gtopdb.chembl_id,gtopdb.xrefs,unii.rxcui,unii.ncit,ndc.applicationnumber,ndc.dosageformname,\
                    ndc.package,openfda.generic_name,openfda.brand_name,openfda.spl_set_id,openfda.application_number"
);
/// The fields a name lookup reads: names, synonyms and types, without the card's packages and
/// cross-references, which for a drug sold in thousands of products overflow the reply limit.
const NAME_READ_FIELDS: &str = "drugbank.name,drugbank.synonyms,chembl.pref_name,chembl.molecule_type,\
                    chembl.molecule_synonyms,drugcentral.synonyms,gtopdb.name,gtopdb.type,gtopdb.synonyms,\
                    unii.display_name,unii.ingredient_type,ndc.producttypename,ndc.nonproprietaryname,\
                    ndc.proprietaryname,openfda.generic_name,openfda.brand_name";
/// Synonym fields the source's free-text search does not reach, such as a development code.
const NAME_FIELDS: &str = "drugbank.synonyms,gtopdb.synonyms,drugcentral.synonyms,\
                    chembl.molecule_synonyms.molecule_synonym";
const SEARCH: Endpoint = SPEC.get("/query").fresh(Freshness::Days(7));
const GET: Endpoint = SPEC.get("/chem").fresh(Freshness::Days(7));
/// Fetch one literal native page with policy applied before cache and transport identity.
pub fn search(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
    offset: u32,
) -> Result<(crate::Mapped<DrugPage>, u32), RequestError> {
    search_fields(leg, query, limit, offset, SEARCH_FIELDS, names::matching)
}
/// Number of native rows considered for promotion on default discovery.
pub const RANKED_ROWS: u32 = 250;
const RANK_FIELDS: &str = "drugbank.synonyms,chembl.molecule_synonyms.molecule_synonym,drugcentral.synonyms,\
                    gtopdb.synonyms,openfda.generic_name,openfda.brand_name";
/// Rank one fixed prefix before applying user offsets. Later rows retain the source order.
/// Return consumed page slots, whether the native read was short and whether
/// the window contained the substance itself before paging.
pub fn search_ranked(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
    offset: u32,
) -> Result<(crate::Mapped<DrugPage>, u32, bool, bool), RequestError> {
    let fields = format!("{SEARCH_FIELDS},{RANK_FIELDS}");
    if offset >= RANKED_ROWS {
        let (mapped, received) =
            search_fields(leg, query, limit, offset, &fields, names::exact_matching)?;
        let short = crate::native_page_short(offset, limit, mapped.value.total, received);
        return Ok((mapped, received, short, false));
    }
    let (mut mapped, received) =
        search_fields(leg, query, RANKED_ROWS, 0, &fields, names::exact_matching)?;
    mapped
        .value
        .items
        .sort_by_key(|row| row.matched_name.is_none());
    // A rejected native row still consumes a position. Never assign its slot to a tail row.
    let substance = names::contains_substance(&mapped.value, query);
    let consumed = received.saturating_sub(offset).min(limit);
    mapped.value.items = mapped
        .value
        .items
        .into_vec()
        .into_iter()
        .skip(offset as usize)
        .take(consumed as usize)
        .collect();
    let short = crate::native_page_short(0, RANKED_ROWS, mapped.value.total, received);
    Ok((mapped, consumed, short, substance))
}
/// A bounded native candidate window, before and after identity admission.
#[derive(Debug)]
pub struct NamePage {
    /// Native matching count, including candidates outside this window.
    pub total: u64,
    /// Native rows consumed before refusal or exact-name filtering.
    pub received: u32,
    /// Admitted rows stating the requested name.
    pub records: Vec<NameRecord>,
    evidence: NamePageEvidence,
}
/// Read the first rows stating one name, across free text and the synonym fields.
pub fn name_records(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
) -> Result<crate::Mapped<NamePage>, RequestError> {
    let phrase = format!("\"{}\"", query.replace('\\', "\\\\").replace('"', "\\\""));
    let scoped = crate::drug_sources::components::allowed_fields(leg, NAME_FIELDS);
    let q = std::iter::once(phrase.clone())
        .chain(
            scoped
                .split(',')
                .filter(|field| !field.is_empty())
                .map(|field| format!("{field}:{phrase}")),
        )
        .collect::<Vec<_>>()
        .join(" OR ");
    let fields = crate::drug_sources::components::allowed_fields(leg, NAME_READ_FIELDS);
    let reply = leg
        .call(
            &SEARCH,
            biomcp_fetch::Input::Params(&[
                ("q", Arg::Text(&q)),
                ("size", Arg::Num(limit as u64)),
                ("fields", Arg::Text(&fields)),
            ]),
            Read::<raw::Page>::json()
                .check(&|_| Ok(()))
                .cache_if(&raw::Page::identities_admitted),
        )?
        .value;
    let total = reply.total;
    let received = reply.hits.len() as u32;
    let mapped = names::name_records(reply, leg, query)
        .map_err(|_| biomcp_fetch::bad_reply(Source::Mychem, None))?;
    Ok(crate::Mapped {
        refusals: mapped.refusals,
        value: NamePage::new(total, received, mapped.value),
        problems: mapped.problems,
    })
}
fn search_fields(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
    offset: u32,
    requested: &str,
    matching: names::NameMatch,
) -> Result<(crate::Mapped<DrugPage>, u32), RequestError> {
    let reply = search_reply(leg, query, limit, offset, requested)?;
    let received = reply.hits.len() as u32;
    map::page(reply, leg, query, matching, |_, _, _, _, _| {})
        .map(|page| (page, received))
        .map_err(|_| biomcp_fetch::bad_reply(Source::Mychem, None))
}
fn search_reply(
    leg: &Leg<'_>,
    query: &str,
    limit: u32,
    offset: u32,
    requested: &str,
) -> Result<raw::Page, RequestError> {
    let fields = crate::drug_sources::components::allowed_fields(leg, requested);
    Ok(leg
        .call(
            &SEARCH,
            biomcp_fetch::Input::Params(&[
                ("q", Arg::Text(query)),
                ("size", Arg::Num(limit as u64)),
                ("from", Arg::Num(offset as u64)),
                ("fields", Arg::Text(&fields)),
            ]),
            Read::<raw::Page>::json()
                .check(&|_| Ok(()))
                .cache_if(&raw::Page::identities_admitted),
        )?
        .value)
}
/// The other records that state a ChEMBL molecule ID among their cross-references. MyChem keys
/// a biologic's ChEMBL-only record by the ID itself, while the record carrying its UNII,
/// DrugBank and RxNorm links states the ID as a cross-reference (1420 review).
pub fn chembl_xref_records(leg: &Leg<'_>, chembl_id: &str) -> Result<Vec<String>, RequestError> {
    let id = chembl_id.to_ascii_uppercase();
    if !id
        .strip_prefix("CHEMBL")
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(biomcp_fetch::bad_reply(Source::Mychem, None));
    }
    let query = format!("drugcentral.xrefs.chembl_id:\"{id}\" OR gtopdb.chembl_id:\"{id}\"");
    let page = search_reply(leg, &query, 10, 0, "drugcentral.xrefs.chembl_id")?;
    Ok(page
        .hits
        .iter()
        .filter_map(crate::raw::Field::as_ref)
        .map(|hit| hit.id.clone())
        .filter(|found| !found.eq_ignore_ascii_case(&id))
        .collect())
}
/// Explain why a DrugBank identifier cannot select a BioMCP MyChem record.
pub fn get_scope(input: &str) -> Option<&'static str> {
    let (prefix, digits) = input.split_at_checked(2)?;
    (prefix.eq_ignore_ascii_case("DB")
        && digits.len() == 5
        && digits.bytes().all(|b| b.is_ascii_digit()))
    .then_some("MyChem.info drug gets accept a drug name or a native MyChem record ID. BioMCP has no DrugBank-ID lookup route.")
}

/// Retrieve an exact native document and verify the returned identity, never searching by name.
pub fn get(leg: &Leg<'_>, id: &str) -> Result<crate::Mapped<DrugDocument>, RequestError> {
    let segment = PathSegment::new(id).map_err(RequestError::Input)?;
    let fields = crate::drug_sources::components::allowed_fields(leg, CARD_FIELDS);
    let (reply, received) = if by_key::keyed(id) {
        by_key::get(leg, id, &fields)?
    } else {
        leg.call(
            &GET.clone().with_segments(&[segment]),
            biomcp_fetch::Input::Params(&[("fields", Arg::Text(&fields))]),
            Read::<raw::Hit>::json().check(&|hit| {
                if hit.id == id || hit.states_chembl_id(id) {
                    Ok(())
                } else {
                    Err(biomcp_decode::BadReply)
                }
            }),
        )
        .map(|received| (received.value, received.meta))?
    };
    let crate::Mapped {
        refusals,
        value:
            record::Card {
                mut card,
                references,
                parents,
            },
        problems,
    } = map::card(reply, &crate::drug_sources::components::on_leg(leg))
        .map_err(|_| biomcp_fetch::bad_reply(Source::Mychem, None))?;
    card.retrieved = crate::received_date(received.fetched);
    Ok(crate::Mapped {
        refusals,
        value: DrugDocument {
            card,
            xrefs: references.into_iter().chain(parents).collect(),
        },
        problems,
    })
}

/// One exact native document, separating its small identity from complete native links.
#[derive(Debug)]
pub struct DrugDocument {
    /// Identity and native aliases, with no implicit product selection.
    pub card: DrugCard,
    /// All checked native cross-references, products and hierarchy links in stable order.
    pub xrefs: Box<[biodata::DrugIdentityRelation]>,
}

/// Publisher components named by the request projection, before disabled fields are removed.
pub fn requested_components(
    search: bool,
    ranked: bool,
) -> impl Iterator<Item = &'static crate::registry::Component> {
    let fields = if search { SEARCH_FIELDS } else { CARD_FIELDS };
    let extra = if ranked { RANK_FIELDS } else { "" };
    crate::drug_sources::components::all().filter(move |component| {
        fields
            .split(',')
            .chain(extra.split(','))
            .any(|field| field.split('.').next() == Some(component.name))
    })
}

/// Complete source policy and command declaration.
pub(crate) mod decl;

//! Canonical mydisease publisher declaration.
mod map;
mod native;
mod raw;
use biomcp_types::{NumericDiseaseId, Source};
use native::Record;
const FIELDS: &str = "mondo,disease_ontology";

/// Turn a saved MyDisease.info disease reply (`/v1/disease/{id}?fields=mondo,disease_ontology`)
/// into the BioData disease its own record states, with no network. BioMCP's disease get builds
/// the same disease from the same record.
pub fn to_disease(reply: &[u8]) -> Result<biodata::Disease, crate::ConvertError> {
    let raw: raw::Document = crate::convert::json(reply)?;
    Ok(map::disease(&record(raw, FIELDS))?)
}

/// Admit the requested components of one record; a component naming another vocabulary is a
/// problem, not a component.
fn record(raw: raw::Document, fields: &str) -> Record {
    // Ignore any unrequested component even when an old replay contains it.
    let mut components = Vec::new();
    let mut problems = crate::mapped::Problems {
        source: Source::MyDisease,
        record: crate::mapped::record(&raw.id),
        list: Vec::new(),
    };
    for (field, name, value, prefix) in [
        ("mondo", "mondo", raw.mondo, "MONDO:"),
        ("disease_ontology", "doid", raw.disease_ontology, "DOID:"),
    ] {
        if !fields.split(',').any(|f| f == field) {
            continue;
        }
        if let Some(value) = problems.field(field, value) {
            if value.id.to_string().starts_with(prefix) {
                components.push(native::component(name, value));
            } else {
                problems.required::<()>(&format!("{field}.id"), None);
            }
        }
    }
    let version = problems.field("_version", raw.version);
    Record {
        #[cfg(feature = "fetch")]
        problems: problems.list,
        returned_id: raw.id,
        version,
        components: components.into(),
    }
}
/// Whether an identifier is a MONDO concept or one that MyDisease resolves through a MONDO cross-reference.
pub fn supported_id(id: &str) -> bool {
    NumericDiseaseId::parse(id).is_some()
}

#[cfg(feature = "fetch")]
/// The MONDO cross-reference field and its source spelling for DOID, OMIM and Orphanet IDs.
pub(super) fn xref(id: &str) -> Option<(&'static str, String)> {
    match NumericDiseaseId::parse(id)? {
        NumericDiseaseId::Doid(code) => Some(("doid", format!("DOID:{code}"))),
        NumericDiseaseId::Omim(code) => Some(("omim", format!("OMIM:{code}"))),
        NumericDiseaseId::Orpha(code) => Some(("orphanet", format!("ORPHANET:{code}"))),
        NumericDiseaseId::Mondo(_) => None,
    }
}

fetch! {
use biodata::Curie;
use biomcp_fetch::Input;
mod labels;
use biomcp_fetch::{Arg, BadReply, Freshness, InputError, Leg, PathSegment, RequestError};
use biomcp_fetch::{KeyUse, SourceSpec, Terms};
use biomcp_types::Use;
/// Complete exact annotation before independently bounded response pages.
#[derive(Debug)]
pub struct Annotation {
    /// Exact identity with optional native alias proof.
    pub card: biomcp_types::DiseaseCard,
    /// One row per distinct synonym text, listing every other component row that states it.
    pub synonyms: Vec<biomcp_types::DiseaseSynonymItem>,
    /// Every native cross-reference with its original source field predicate.
    pub xrefs: Vec<biodata::DiseaseRelation>,
    /// Direct component parents, without ancestors or alternatives.
    pub parents: Vec<biodata::DiseaseRelation>,
}
/// Read and map one exact annotation without additional source requests.
pub fn annotation(leg: &Leg<'_>, id: &Curie) -> Result<crate::Mapped<Annotation>, RequestError> {
    let (requested_id, record) = get(leg, id)?;
    map::annotation(requested_id, record)
}
/// Read a MONDO record only when the publisher's MONDO component is available by policy.
pub fn mondo_annotation(
    leg: &Leg<'_>,
    id: &Curie,
) -> Result<crate::Mapped<Annotation>, RequestError> {
    if decl::MONDO_COMPONENT.disabled_on_leg(leg) {
        return Err(crate::disease_sources::components::disabled(
            Source::MyDisease,
        ));
    }
    annotation(leg, id)
}
/// Read direct parents' own labels in one batch; ancestors are never read.
/// Keys are the parent identifiers; a parent without a self-stated label is left out.
pub fn parent_labels(
    leg: &Leg<'_>,
    ids: &[Curie],
) -> Result<crate::Mapped<std::collections::HashMap<String, biodata::Text>>, RequestError> {
    let mut keys: Vec<Box<str>> = Vec::new();
    for id in ids {
        let key: Box<str> = id.to_string().into();
        if supported_id(&key) && !keys.contains(&key) {
            keys.push(key);
        }
    }
    if keys.is_empty() {
        return Ok(map::labels(raw::LabelHits(Vec::new()), &[]));
    }
    let fields = crate::disease_sources::components::allowed_fields(leg, LABEL_FIELDS)?;
    let hits = leg
        .call(
            &LABELS,
            Input::Params(&[("ids", Arg::Ids(&keys)), ("fields", Arg::Text(&fields))]),
            biomcp_fetch::Read::<raw::LabelHits>::json(),
        )?
        .value;
    Ok(map::labels(hits, ids))
}
use std::time::Duration;
/// Publisher policy shared by health, admission and response outcomes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::MyDisease,
    base: "https://mydisease.info/v1",
    terms: Terms {
        name: "MyDisease source-specific terms",
        url: "https://docs.mydisease.info/en/latest/doc/data.html",
        usage: Use::Attribution,
    },
    quota: &crate::quotas::BIOTHINGS,
    key: KeyUse::None,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
const GET: biomcp_fetch::Endpoint = SPEC.get("/disease").fresh(Freshness::Days(7));
const LABELS: biomcp_fetch::Endpoint = SPEC
    .post_form("/disease")
    .idempotent()
    .fresh(Freshness::Days(7));
const LABEL_FIELDS: &str = "mondo.mondo,mondo.label,disease_ontology.doid,disease_ontology.name";

pub(crate) const ABSENCE_SCOPE: &str = "MyDisease.info found no matching record. Cross-reference lookups require a matching MONDO record.";
/// Read one exact MONDO annotation, or the MONDO annotation that cross-references a DOID, OMIM or Orphanet
/// identifier, with no search, fallback or fanout.
fn get(leg: &Leg<'_>, id: &Curie) -> Result<(Curie, Record), RequestError> {
    if !supported_id(id.as_str()) {
        return Err(InputError::Path.into());
    }
    // MyDisease matches IDs exactly, so read the one canonical spelling.
    let id = &biomcp_types::canonical_disease_id(id.as_str())
        .parse::<Curie>()
        .map_err(|_| InputError::Path)?;
    let identifier = xref(id.as_str()).map_or_else(|| id.to_string(), |(_, spelling)| spelling);
    let fields = crate::disease_sources::components::allowed_fields(leg, FIELDS)?;
    let endpoint = GET.clone().with_segments(&[PathSegment::new(&identifier)?]);
    let raw = leg
        .call(
            &endpoint,
            Input::Params(&[("fields", Arg::Text(&fields))]),
            biomcp_fetch::Read::<raw::Document>::json().check(&|record| {
                if record.matches(id, &fields) {
                    Ok(())
                } else {
                    Err(BadReply)
                }
            }),
        )
        .map(|received| received.value)?;
    Ok((id.clone(), record(raw, &fields)))
}

/// Complete source policy and command declaration.
pub(crate) mod decl;
}

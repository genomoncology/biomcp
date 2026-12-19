//! Orphanet-to-OMIM relations as published in Orphadata product 1.
use super::product1::natives;
use crate::mapped::Problems;
use biodata::{Attribution, Curie, Disease, DiseaseConcept};
#[cfg(feature = "fetch")]
use biomcp_decode::BadReply;
use serde::{Deserialize, Serialize};

/// Orphadata's file host.
pub(super) const BASE: &str = "https://www.orphadata.com";
/// Product 1's path on the Orphadata host.
const PATH: &str = "/data/xml/en_product1.xml";

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Native {
    pub(super) code: Option<String>,
    pub(super) name: Option<String>,
    pub(super) disorder_type: Option<String>,
    pub(super) date: String,
    pub(super) version: Option<String>,
    pub(super) omim: Vec<Omim>,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Omim {
    pub(super) id: Option<String>,
    pub(super) relation: Option<String>,
}

/// Turn a saved Orphadata product 1 file (`/data/xml/en_product1.xml`) into the BioData disease
/// each disorder with an ORPHA code states, in file order, with no network. BioMCP's Orphadata
/// disease card maps each stored disorder the same way.
pub fn to_diseases(reply: &[u8]) -> Result<Vec<Disease>, crate::ConvertError> {
    let mut diseases = Vec::new();
    for row in natives(reply)? {
        // BioMCP finds a stored disorder only by its numeric ORPHA code.
        let Some(code) = row.code.as_deref().filter(|code| digits(code)) else {
            continue;
        };
        let id: Curie = format!("ORPHA:{code}")
            .parse()
            .map_err(|_| crate::ConvertError::Record)?;
        let mut cx = Problems {
            source: biomcp_types::Source::Orphadata,
            record: crate::mapped::record(&id),
            list: Vec::new(),
        };
        diseases.push(row.disease(id, &format!("{BASE}{PATH}"), &mut cx));
    }
    Ok(diseases)
}

#[cfg(feature = "fetch")]
impl Row for Native {
    const REQUIRE_ACCEPTED_ROWS: bool = true;

    fn decode_document(body: &[u8]) -> Result<Vec<String>, BadReply> {
        natives(body)?.iter().map(encode_bundle_row).collect()
    }

    fn keys(&self) -> Keys {
        let exact = self
            .code
            .as_deref()
            .filter(|code| digits(code))
            .map(|code| (KeyKind::Id, code.into()))
            .into_iter()
            .collect();
        Keys {
            exact,
            words: Vec::new(),
        }
    }

    fn data_date(&self) -> Option<&str> {
        Some(&self.date)
    }
}

fn digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

impl Native {
    /// The disease this disorder states; the public conversion and the card share it.
    pub(super) fn disease(&self, id: Curie, url: &str, cx: &mut Problems) -> Disease {
        {
            let mut record = Disease::new(
                {
                    let mut record = DiseaseConcept::default();
                    record.id = Some(id);
                    record.label = cx.text("Name", self.name.as_deref());
                    record
                },
                self.attribution(url, cx),
            );
            record.disorder_type = cx.text("DisorderType", self.disorder_type.as_deref());
            record
        }
    }
    fn attribution(&self, url: &str, cx: &mut Problems) -> Attribution {
        {
            let mut converted = Attribution::new(biomcp_types::Source::Orphadata.text());
            converted.record = cx.record.clone();
            converted.release = cx.text("JDBOR.date", Some(&self.date));
            converted.version = cx.text("JDBOR.version", self.version.as_deref());
            converted.url = cx.text("url", Some(url));
            converted
        }
    }
}

fetch! {
use crate::mapped::Mapped;
use biodata::{DiseaseEndpoint, DiseaseRelation};
use biomcp_fetch::{
    Bundle, DocumentMedia, Fetch, Find, Freshness, KeyKind, Keys, Leg, RequestError, Row,
    RowFormat, encode_bundle_row,
};
use biomcp_types::{DiseaseCard, DiseaseSection};

pub(super) const NAME: &str = "orphadata-xrefs";
const FILE: Bundle<Native> = Bundle {
    spec: &super::SPEC,
    name: NAME,
    path: PATH,
    fresh: Freshness::Days(30),
    row: std::marker::PhantomData,
    format: RowFormat::Document {
        media: DocumentMedia::Xml,
    },
};

pub(crate) const SCHEDULED: &[&dyn biomcp_fetch::ScheduledBundle] = &[&FILE];

pub(super) fn sync(fetch: &Fetch) -> Result<Mapped<biomcp_types::SyncResult>, RequestError> {
    fetch
        .sync(&FILE)
        .map(|info| crate::mapped::bundle_sync(FILE.spec.source, info))
}

pub(super) fn state(leg: &Leg<'_>) -> Result<biomcp_types::LocalBundleState, RequestError> {
    leg.stored_bundle_state(&FILE)
}

/// Whether the product 1 cross-reference file is already stored locally.
pub fn xrefs_stored(leg: &Leg<'_>) -> Result<bool, RequestError> {
    Ok(leg.stored_bundle_state(&FILE)? != biomcp_types::LocalBundleState::Missing)
}

fn disorder_rows(
    leg: &Leg<'_>,
    id: &Curie,
) -> Result<(Curie, Vec<Native>, biomcp_fetch::BundleInfo), RequestError> {
    let code = super::orpha_code(id.as_str()).ok_or(biomcp_fetch::InputError::Path)?;
    let canonical = format!("ORPHA:{code}")
        .parse()
        .map_err(|_| biomcp_fetch::InputError::Serialization)?;
    let (rows, info) = leg.stored_rows(&FILE, Find::Exact(KeyKind::Id, code))?;
    Ok((canonical, rows, info))
}

/// Read the disorder identity and classification from the product 1 catalog.
pub fn card(leg: &Leg<'_>, id: &Curie) -> Result<Mapped<Option<DiseaseCard>>, RequestError> {
    let (returned_id, rows, info) = disorder_rows(leg, id)?;
    let mut cx = Problems {
        source: FILE.spec.source,
        record: crate::mapped::record(&returned_id),
        list: crate::mapped::bundle_problems(FILE.spec.source, &info),
    };
    let url = format!("{BASE}{PATH}");
    let value = rows.first().map(|row| DiseaseCard {
        requested_id: id.clone(),
        returned_id: returned_id.clone(),
        alias: None,
        disease: row.disease(returned_id.clone(), &url, &mut cx),
        sections: Box::new([DiseaseSection::Prevalence]),
        components: Box::default(),
    });
    Ok(Mapped {
        value,
        problems: cx.list,
        refusals: crate::bundle_mapping::bundle_refusals(&info),
    })
}

/// Read OMIM mappings for the requested ORPHA code, keeping the publisher's direction.
pub fn omim_xrefs(leg: &Leg<'_>, id: &Curie) -> Result<Mapped<Vec<DiseaseRelation>>, RequestError> {
    let (subject_id, rows, info) = disorder_rows(leg, id)?;
    let mut mapped = Mapped {
        value: Vec::new(),
        problems: crate::mapped::bundle_problems(FILE.spec.source, &info),
        refusals: crate::bundle_mapping::bundle_refusals(&info),
    };
    let url = format!("{BASE}{PATH}");
    for row in rows {
        push_omim_relations(&mut mapped, &subject_id, row, &url);
    }
    Ok(mapped)
}

pub(super) fn push_omim_relations(
    mapped: &mut Mapped<Vec<DiseaseRelation>>,
    subject_id: &Curie,
    row: Native,
    url: &str,
) {
    let mut cx = Problems {
        source: biomcp_types::Source::Orphadata,
        record: crate::mapped::record(subject_id),
        list: Vec::new(),
    };
    let subject = {
        let mut record = DiseaseEndpoint::new(subject_id.clone());
        record.label = cx.text("Name", row.name.as_deref());
        record
    };
    let attribution = row.attribution(url, &mut cx);
    for mapping in row.omim {
        if let Some(relation) = relation(mapping, &subject, &attribution, &mut cx) {
            mapped.value.push(relation);
        } else {
            mapped.refusals = crate::Refusal::Refused;
        }
    }
    mapped.problems.extend(cx.list);
}

fn relation(
    mapping: Omim,
    subject: &DiseaseEndpoint,
    attribution: &Attribution,
    cx: &mut Problems,
) -> Option<DiseaseRelation> {
    let field = "ExternalReference.Reference";
    let number = cx.required(field, mapping.id.as_deref().filter(|value| digits(value)))?;
    let id = cx.optional(field, Some(format!("OMIM:{number}").parse()))?;
    let code = mapping
        .relation
        .as_deref()
        .and_then(|text| text.split_whitespace().next())
        .unwrap_or("ExternalReference");
    let predicate = cx.optional(
        "DisorderMappingRelation",
        Some(format!("orphadata:{code}").parse()),
    )?;
    Some({
        let mut record = DiseaseRelation::new(
            subject.clone(),
            predicate,
            DiseaseEndpoint::new(id),
            attribution.clone(),
        );
        record.description = mapping.relation.map(Into::into);
        record
    })
}
}

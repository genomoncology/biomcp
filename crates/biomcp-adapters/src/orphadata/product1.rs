//! Orphadata product 1's XML shape, decoded into one row per disorder.
use super::xml::{
    Availability, ExternalReferenceSource, Label, MIN_DISORDERS_REQUIRING_ASSOCIATIONS, Term,
    check_list_count, label, term,
};
use biomcp_decode::BadReply;
use serde::Deserialize;

#[derive(Deserialize)]
struct Jdbor {
    #[serde(rename = "@date")]
    date: String,
    #[serde(rename = "@version")]
    version: Option<String>,
    #[serde(rename = "Availability")]
    availability: Availability,
    #[serde(rename = "DisorderList")]
    disorders: Disorders,
}

#[derive(Deserialize)]
struct Disorders {
    #[serde(rename = "Disorder")]
    items: Option<Vec<Disorder>>,
}

#[derive(Deserialize)]
struct Disorder {
    #[serde(rename = "OrphaCode")]
    code: Option<Label>,
    #[serde(rename = "Name")]
    name: Option<Label>,
    #[serde(rename = "DisorderType")]
    disorder_type: Option<Term>,
    #[serde(rename = "ExternalReferenceList")]
    references: Option<References>,
    #[serde(rename = "DisorderExternalReferenceSourceAssociationList")]
    njdbor_references: Option<NjdborReferences>,
}

#[derive(Deserialize)]
struct References {
    #[serde(rename = "@count")]
    count: Option<String>,
    #[serde(rename = "ExternalReference")]
    items: Option<Vec<Reference>>,
}

#[derive(Deserialize)]
struct Reference {
    #[serde(rename = "Source")]
    source: Option<Label>,
    #[serde(rename = "Reference")]
    id: Option<Label>,
    #[serde(rename = "DisorderMappingRelation")]
    relation: Option<Term>,
}

#[derive(Deserialize)]
struct NjdborReferences {
    #[serde(rename = "@count")]
    count: Option<String>,
    #[serde(rename = "DisorderExternalReferenceSourceAssociation")]
    items: Option<Vec<NjdborReference>>,
}

#[derive(Deserialize)]
struct NjdborReference {
    #[serde(rename = "ExternalReferenceSource")]
    source: Option<ExternalReferenceSource>,
    #[serde(rename = "Reference")]
    id: Option<Label>,
    #[serde(rename = "DisorderMappingProximityRelationship")]
    relation: Option<Term>,
}

/// Product 1 disorders in file order, each with its OMIM mappings; the public conversion and the
/// stored bundle rows share this decoding. Supports both legacy `<JDBOR>` and v1.15+ `<NJDBOR>`.
pub(super) fn natives(body: &[u8]) -> Result<Vec<super::mappings::Native>, BadReply> {
    let text = std::str::from_utf8(body).map_err(|_| BadReply)?;
    let document: Jdbor = quick_xml::de::from_str(text).map_err(|_| BadReply)?;
    document.availability.check()?;
    if document.date.trim().is_empty() {
        return Err(BadReply);
    }
    let disorders = document
        .disorders
        .items
        .filter(|rows| !rows.is_empty())
        .ok_or(BadReply)?;
    let mut rows = Vec::with_capacity(disorders.len());
    let mut total_references = 0usize;
    let mut sourced_references = 0usize;
    let mut total_omim = 0usize;
    for disorder in disorders {
        let mut omim = Vec::new();
        if let Some(list) = disorder.references {
            check_list_count(list.count.as_deref(), list.items.as_deref())?;
            for row in list.items.into_iter().flatten() {
                total_references += 1;
                let source = label(row.source);
                if source.is_some() {
                    sourced_references += 1;
                }
                if source.as_deref() == Some("OMIM") {
                    omim.push(super::mappings::Omim {
                        id: label(row.id),
                        relation: term(row.relation),
                    });
                }
            }
        }
        if let Some(list) = disorder.njdbor_references {
            check_list_count(list.count.as_deref(), list.items.as_deref())?;
            for row in list.items.into_iter().flatten() {
                total_references += 1;
                let source = row.source.and_then(|item| label(item.source));
                if source.is_some() {
                    sourced_references += 1;
                }
                if source.as_deref() == Some("OMIM") {
                    omim.push(super::mappings::Omim {
                        id: label(row.id),
                        relation: term(row.relation),
                    });
                }
            }
        }
        total_omim += omim.len();
        rows.push(super::mappings::Native {
            code: label(disorder.code),
            name: label(disorder.name),
            disorder_type: term(disorder.disorder_type),
            date: document.date.clone(),
            version: document.version.clone(),
            omim,
        });
    }
    if total_references > 0 && sourced_references == 0 {
        return Err(BadReply);
    }
    if rows.len() >= MIN_DISORDERS_REQUIRING_ASSOCIATIONS && total_omim == 0 {
        return Err(BadReply);
    }
    Ok(rows)
}

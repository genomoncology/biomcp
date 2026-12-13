//! One publisher-documented per-pathway GPML request, with no catalog fallback.
use super::{
    SPEC,
    gpml_raw::{Document, MAX_BYTES},
};
use crate::Mapped;
use crate::mapped::{Problems, problem, record};
use biodata::{Pathway, PathwayId, PathwayMember, PathwaySourceRef, Text, WikiPathwaysId};
use biomcp_fetch::{Freshness, Leg, RequestError};
use biomcp_fetch::{Input, Read};
use biomcp_types::{Source, pathway_header};
use std::collections::BTreeSet;

/// Gene-product references and observed source node counts, before mapping.
#[derive(Debug)]
pub struct Members {
    /// Native gene-product data nodes with references, including repeated references.
    pub items: Vec<PathwayMember>,
    /// Gene-product nodes that could not supply a usable reference row.
    pub unmapped: u64,
    /// The pathway as GPML names it: its source-stated name and its own full WP identifier and
    /// r revision, never the catalog's date.
    pub pathway: Pathway,
    /// All DataNodes, including excluded Metabolite and Pathway nodes.
    pub data_nodes: u64,
}
fn invalid() -> RequestError {
    biomcp_fetch::SourceError {
        source: Source::WikiPathways,
        reason: biomcp_types::Reason::BadReply,
        status: Some(200),
        tls_cause: None,
        retry_after: None,
    }
    .into()
}

/// Fetch exactly the publisher's documented GPML locator and validate identity before caching.
pub fn members(leg: &Leg<'_>, id: &WikiPathwaysId) -> Result<Mapped<Members>, RequestError> {
    let endpoint = SPEC
        .get("/wikipathways-assets/pathways")
        .with_path(format!("/wikipathways-assets/pathways/{id}/{id}.gpml"))?
        .once()
        .application_octet_stream()
        .bytes(MAX_BYTES)
        .fresh(Freshness::Days(7));
    let (document, _) = leg
        .call(
            &endpoint,
            Input::Params(&[]),
            Read::<Document>::xml().check(&|value| value.matches(id)),
        )
        .map(|received| (received.value, received.meta))?;
    let mut p = Problems {
        source: Source::WikiPathways,
        record: record(id),
        list: Vec::new(),
    };
    let mut items = Vec::new();
    let mut ids = BTreeSet::new();
    let mut duplicates = BTreeSet::new();
    for node in &document.nodes {
        if let Some(id) = &node.id
            && !ids.insert(id.clone())
        {
            duplicates.insert(id.clone());
        }
    }
    let data_nodes = document.nodes.len() as u64;
    let mut refusals = crate::Refusal::None;
    let mut unmapped = 0;
    for node in document.nodes {
        let Some(kind @ ("GeneProduct" | "Protein" | "Rna")) = node.kind.as_deref() else {
            if node.namespace.as_deref().is_none_or(str::is_empty) {
                p.required::<()>(
                    &format!(
                        "data_nodes.{}.xref",
                        node.kind.as_deref().unwrap_or("unknown")
                    ),
                    None,
                );
            }
            continue;
        };
        if let Some(member) = member(&node, kind, &duplicates, &mut p, &mut refusals)? {
            items.push(member);
        } else {
            unmapped += 1;
            let record = node
                .id
                .as_deref()
                .and_then(|id| p.text("genes.node_id", Some(id)))
                .or_else(|| p.text("genes.name", node.label.as_deref()));
            p.list
                .push(problem(Source::WikiPathways, record, "genes.gene"));
        }
    }
    let name = p.text("name", document.name.as_deref());
    Ok(Mapped {
        refusals,
        value: Members {
            items,
            unmapped,
            pathway: pathway_header(
                PathwayId::Wikipathways(id.clone()),
                name,
                None,
                Some(document.version.parse().map_err(|_| invalid())?),
            ),
            data_nodes,
        },
        problems: p.list,
    })
}

fn member(
    node: &super::gpml_raw::Node,
    kind: &str,
    duplicates: &BTreeSet<String>,
    p: &mut Problems,
    refusals: &mut crate::Refusal,
) -> Result<Option<PathwayMember>, RequestError> {
    let node_id = p.optional(
        "genes.node_id",
        node.id.as_deref().map(|v| {
            Text::new(v)
                .map_err(|_| ())
                .and_then(|t| if t.as_str() == v { Ok(t) } else { Err(()) })
        }),
    );
    if node.id.is_some() && node_id.is_none() {
        *refusals = crate::Refusal::Refused;
        return Ok(None);
    }
    if node.id.as_ref().is_some_and(|id| duplicates.contains(id)) {
        p.required::<()>("genes.node_id", None);
        *refusals = crate::Refusal::Refused;
        return Ok(None);
    }
    let Some(native) = node.value.as_deref().filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let value = p.optional(
        "genes.reference",
        Some(
            Text::new(native)
                .map_err(|_| ())
                .and_then(|t| if t.as_str() == native { Ok(t) } else { Err(()) }),
        ),
    );
    let Some(value) = value else {
        *refusals = crate::Refusal::Refused;
        return Ok(None);
    };
    if node.namespace.as_deref().is_none_or(str::is_empty) {
        p.required::<()>("genes.reference", None);
    }
    Ok(Some({
        let mut record = PathwayMember::new(
            PathwaySourceRef::new(
                node.namespace
                    .as_deref()
                    .and_then(|value| p.text("genes.namespace", Some(value)))
                    .into(),
                value,
            ),
            1,
        );
        record.node_id = node_id;
        record.name = p.text("genes.name", node.label.as_deref());
        record.schema_class = Some(kind.parse().map_err(|_| invalid())?);
        record
    }))
}

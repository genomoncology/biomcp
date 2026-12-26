use super::raw;
use biodata::{
    Attribution, PhenotypeHierarchyLink, PhenotypeHierarchyRelation, PhenotypeSynonym,
    PhenotypeSynonymClass, PhenotypeXref,
};
type Rows = (
    Option<Box<[PhenotypeSynonym]>>,
    Option<Box<[PhenotypeXref]>>,
    Option<Box<[PhenotypeHierarchyLink]>>,
);
pub(super) fn rows(
    node: &mut raw::Node,
    attribution: &Attribution,
    problems: &mut crate::mapped::Problems,
    refusals: &mut crate::Refusal,
) -> Rows {
    // Monarch's general list repeats the synonyms that its lists by relationship hold (1677).
    let related: std::collections::BTreeSet<&str> = [
        &node.exact_synonym,
        &node.broad_synonym,
        &node.narrow_synonym,
        &node.related_synonym,
    ]
    .into_iter()
    .flatten()
    .flat_map(|rows| rows.iter().map(AsRef::as_ref))
    .collect();
    let mut synonyms = Vec::new();
    let mut available = false;
    for (rows, relationship) in [
        (&node.synonym, None),
        (&node.exact_synonym, Some(PhenotypeSynonymClass::Exact)),
        (&node.broad_synonym, Some(PhenotypeSynonymClass::Broad)),
        (&node.narrow_synonym, Some(PhenotypeSynonymClass::Narrow)),
        (&node.related_synonym, Some(PhenotypeSynonymClass::Related)),
    ] {
        if let Some(rows) = rows {
            available = true;
            let rows = rows
                .iter()
                .filter(|value| relationship.is_some() || !related.contains(value.as_ref()));
            synonyms.extend(rows.map(|value| {
                let mut record = PhenotypeSynonym::new(value.clone(), attribution.clone());
                record.relationship = relationship;
                record
            }));
        }
    }
    let xrefs = node.xref.as_deref().or(node.xref_null.then_some(&[]));
    let xrefs = xrefs.map(|rows| {
        rows.iter()
            .map(|id| PhenotypeXref::new(id.clone(), attribution.clone()))
            .collect()
    });
    let hierarchy = node.node_hierarchy.take().and_then(|hierarchy| {
        if hierarchy.super_classes.is_none() && hierarchy.sub_classes.is_none() {
            return None;
        }
        let mut links = Vec::new();
        for (field, rows, relation) in [
            (
                "node_hierarchy.super_classes",
                hierarchy.super_classes,
                PhenotypeHierarchyRelation::Parent,
            ),
            (
                "node_hierarchy.sub_classes",
                hierarchy.sub_classes,
                PhenotypeHierarchyRelation::Child,
            ),
        ] {
            for row in problems.records(field, rows, refusals) {
                links.push({
                    let mut record =
                        PhenotypeHierarchyLink::new(row.id, relation, attribution.clone());
                    record.label = problems.required_field(&format!("{field}.name"), row.name);
                    record
                });
            }
        }
        Some(links.into())
    });
    (available.then(|| synonyms.into()), xrefs, hierarchy)
}

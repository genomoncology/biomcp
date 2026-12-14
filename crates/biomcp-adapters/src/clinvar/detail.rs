use crate::xml_element::{Element, body_nodes, descendants};
use biodata::{
    AssertionCondition, AssertionConditionRelationship, AssertionDetail, AssertionObservation,
    SourceReference, SourceReferenceRole, SourceText, Text,
};
use biomcp_decode::BadReply;
pub(super) fn rcv_conditions(
    record: Element<'_>,
    problems: &mut crate::mapped::Problems,
) -> Result<Vec<AssertionCondition>, BadReply> {
    let Some(list) = record.child("ClassifiedConditionList")? else {
        return Ok(Vec::new());
    };
    list.children("ClassifiedCondition")?
        .into_iter()
        .map(|c| condition(c.attr("DB")?, c.attr("ID")?, Some(c.text()?), problems))
        .collect()
}
fn condition(
    db: Option<String>,
    id: Option<String>,
    label: Option<String>,
    problems: &mut crate::mapped::Problems,
) -> Result<AssertionCondition, BadReply> {
    let qualified = problems.optional(
        "conditions.id",
        match (&db, &id) {
            (_, Some(id)) if id.contains(':') => Some(id.parse()),
            (Some(db), Some(id)) => Some(format!("{db}:{id}").parse()),
            _ => None,
        },
    );
    Ok({
        let mut record = AssertionCondition::default();
        record.database = problems.checked_text("conditions.database", db.as_deref());
        record.accession = problems.checked_text("conditions.accession", id.as_deref());
        record.id = qualified;
        record.label = problems.text("conditions.label", label.as_deref());
        record
    })
}
pub(super) fn submission(
    record: Element<'_>,
    classification: Option<Element<'_>>,
    problems: &mut crate::mapped::Problems,
) -> Result<AssertionDetail, BadReply> {
    let mut detail = AssertionDetail::default();
    let mut methods = Vec::new();
    let mut references = Vec::new();
    let mut observations = Vec::new();
    let support = SourceReferenceRole::ClassificationSupport;
    for (name, node) in body_nodes(record.0)? {
        match name.as_str() {
            "Classification" => {
                for (name, child) in body_nodes(node.0)? {
                    if name == "Citation" {
                        add_references(child, support, None, problems, &mut references)?;
                    } else if classification
                        .is_some_and(|group| group.0.as_ptr() == child.0.as_ptr())
                    {
                        references.extend(classification_references(child, problems)?);
                    }
                }
            }
            "AttributeSet" => {
                let mut group = Vec::new();
                let mut assertion_method = false;
                for attribute in node.children("Attribute")? {
                    if attribute.attr("Type")?.as_deref() == Some("AssertionMethod") {
                        assertion_method = true;
                        group.extend(problems.text("methods", Some(&attribute.text()?)));
                    }
                }
                // A set with several labels identifies no unique method for its references.
                let method = match group.as_slice() {
                    [method] => Some(method),
                    _ => None,
                };
                let role = if assertion_method {
                    SourceReferenceRole::Method
                } else {
                    SourceReferenceRole::Cited
                };
                add_citations(node, role, method, problems, &mut references)?;
                methods.extend(group);
            }
            "ObservedInList" => {
                for observation in node.children("ObservedIn")? {
                    observations.push(observed(observation, problems, &mut references)?);
                }
            }
            _ => add_citations(
                node,
                SourceReferenceRole::Cited,
                None,
                problems,
                &mut references,
            )?,
        }
    }
    detail.methods = methods.into();
    detail.references = references.into();
    detail.conditions = conditions(record, problems)?.into();
    detail.condition_relationships = relationships(record, problems)?.into();
    detail.observations = observations.into();
    Ok(detail)
}

fn observed(
    node: Element<'_>,
    problems: &mut crate::mapped::Problems,
    references: &mut Vec<SourceReference>,
) -> Result<AssertionObservation, BadReply> {
    let mut row = AssertionObservation::default();
    row.origin = problems.text(
        "observations.origin",
        node.value(&["Sample", "Origin"])?.as_deref(),
    );
    row.species = problems.text(
        "observations.species",
        node.value(&["Sample", "Species"])?.as_deref(),
    );
    row.affected_status = problems.text(
        "observations.affected_status",
        node.value(&["Sample", "AffectedStatus"])?.as_deref(),
    );
    let mut first_method = true;
    for (name, child) in body_nodes(node.0)? {
        if name == "Method" {
            let method = problems.text(
                "observations.method",
                child.value(&["MethodType"])?.as_deref(),
            );
            add_citations(
                child,
                SourceReferenceRole::Method,
                method.as_ref(),
                problems,
                references,
            )?;
            if std::mem::take(&mut first_method) {
                row.method = method;
            }
        } else {
            add_citations(
                child,
                SourceReferenceRole::Cited,
                None,
                problems,
                references,
            )?;
        }
    }
    Ok(row)
}

pub(super) fn classification_references(
    node: Element<'_>,
    problems: &mut crate::mapped::Problems,
) -> Result<Vec<SourceReference>, BadReply> {
    let mut references = Vec::new();
    add_citations(
        node,
        SourceReferenceRole::ClassificationSupport,
        None,
        problems,
        &mut references,
    )?;
    Ok(references)
}

fn add_citations(
    node: Element<'_>,
    role: SourceReferenceRole,
    method: Option<&Text>,
    problems: &mut crate::mapped::Problems,
    references: &mut Vec<SourceReference>,
) -> Result<(), BadReply> {
    for citation in descendants(node.0, "Citation")? {
        add_references(citation, role, method, problems, references)?;
    }
    Ok(())
}

fn add_references(
    citation: Element<'_>,
    role: SourceReferenceRole,
    method: Option<&Text>,
    problems: &mut crate::mapped::Problems,
    references: &mut Vec<SourceReference>,
) -> Result<(), BadReply> {
    let citation_type = citation.attr("Type")?.map(SourceText::from);
    let abbreviation = citation.attr("Abbrev")?.map(SourceText::from);
    for id in citation.children("ID")? {
        let system = id.attr("Source")?;
        let system = problems.text("references.system_name", system.as_deref());
        if let Some(id) = problems.text("references.id", Some(&id.text()?)) {
            let mut reference = crate::assertion::reference(role, system, id, problems);
            reference.method = method.cloned();
            reference.citation_type = citation_type.clone();
            reference.abbreviation = abbreviation.clone();
            references.push(reference);
        }
    }
    Ok(())
}
pub(super) fn conditions(
    record: Element<'_>,
    problems: &mut crate::mapped::Problems,
) -> Result<Vec<AssertionCondition>, BadReply> {
    let mut conditions = Vec::new();
    for set in record.children("TraitSet")? {
        for trait_ in set.children("Trait")? {
            conditions.extend(trait_conditions(trait_, problems)?);
        }
    }
    Ok(conditions)
}
fn relationships(
    record: Element<'_>,
    problems: &mut crate::mapped::Problems,
) -> Result<Vec<AssertionConditionRelationship>, BadReply> {
    let mut relationships = Vec::new();
    for set in record.children("TraitSet")? {
        for trait_ in set.children("Trait")? {
            for related in trait_.children("TraitRelationship")? {
                relationships.push({
                    let mut record = AssertionConditionRelationship::default();
                    record.relationship_type = problems.text(
                        "condition_relationships.relationship_type",
                        related.attr("Type")?.as_deref(),
                    );
                    record.source_conditions = trait_conditions(trait_, problems)?.into();
                    record.related_conditions = trait_conditions(related, problems)?.into();
                    record
                });
            }
        }
    }
    Ok(relationships)
}
fn trait_conditions(
    trait_: Element<'_>,
    problems: &mut crate::mapped::Problems,
) -> Result<Vec<AssertionCondition>, BadReply> {
    let mut preferred = None;
    let mut labels = Vec::new();
    for name in trait_.children("Name")? {
        if let Some(value) = name.child("ElementValue")? {
            let label = value.text()?;
            if value.attr("Type")?.as_deref() == Some("Preferred") {
                preferred = Some(label.clone());
            }
            labels.push(label);
        }
    }
    let label = preferred.or_else(|| {
        if labels.len() == 1 {
            labels.pop()
        } else {
            None
        }
    });
    let refs = trait_.children("XRef")?;
    if refs.is_empty() {
        return if label.is_some() {
            Ok(vec![condition(None, None, label, problems)?])
        } else {
            Ok(Vec::new())
        };
    }
    refs.into_iter()
        .map(|reference| {
            condition(
                reference.attr("DB")?,
                reference.attr("ID")?,
                label.clone(),
                problems,
            )
        })
        .collect()
}

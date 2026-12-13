//! Map the aggregate classifications on ClinVar records.
use super::map::{DOMAINS, attribution};
use crate::xml_element::{Element, body_nodes};
use biodata::{
    AssertionCondition, AssertionDetail, AssertionKind, ClassificationType, VariantAssertion,
    VariantRef,
};
use biomcp_decode::BadReply;

/// Children of a ClinVar classification element that hold no classification type: every other
/// child ClinVar's VCV schema (2.0 to 2.6) allows in an aggregate or submitted classification.
const NOT_TYPES: [&str; 7] = [
    "NoClassification",
    "ReviewStatus",
    "Citation",
    "Comment",
    "ExplanationOfClassification",
    "ClassificationScore",
    "XRef",
];

/// Each classification type element, the listed types first in BioData's order. A type ClinVar
/// adds later keeps its element name and is reported as a problem, never dropped or read as no
/// classification.
pub(super) fn types(
    class: Element<'_>,
) -> Result<Vec<(ClassificationType, Element<'_>)>, BadReply> {
    let mut found: Vec<_> = body_nodes(class.0)?
        .into_iter()
        .filter(|(name, _)| !NOT_TYPES.contains(&name.as_str()))
        .map(|(name, node)| {
            let listed = DOMAINS.iter().position(|(element, _)| *element == name);
            let domain = listed.and_then(|i| DOMAINS.get(i)).map_or_else(
                || ClassificationType::Unknown(name.as_str().into()),
                |(_, domain)| domain.clone(),
            );
            (listed.unwrap_or(DOMAINS.len()), domain, node)
        })
        .collect();
    found.sort_by_key(|(order, _, _)| *order);
    Ok(found
        .into_iter()
        .map(|(_, domain, node)| (domain, node))
        .collect())
}

/// Record a classification type ClinVar added after this mapping was written.
pub(super) fn unlisted(domain: &ClassificationType, problems: &mut crate::mapped::Problems) {
    if domain.is_unknown() {
        crate::mapped::push_problem(
            &mut problems.list,
            problems.source,
            problems.record.clone(),
            "classification_type",
        );
    }
}

pub(super) fn has_classification(class: Option<Element<'_>>) -> Result<bool, BadReply> {
    class.map_or(Ok(false), |class| Ok(!types(class)?.is_empty()))
}
pub(super) fn aggregate(
    record: Element<'_>,
    class: Element<'_>,
    kind: AssertionKind,
    subject: VariantRef,
    conditions: Vec<AssertionCondition>,
    problems: &mut crate::mapped::Problems,
    refusals: &mut crate::Refusal,
) -> Result<Vec<VariantAssertion>, BadReply> {
    problems.record = record.attr("Accession")?.and_then(crate::mapped::record);
    let mut rows = Vec::new();
    for (domain, group) in types(class)? {
        unlisted(&domain, problems);
        let descriptions = group.children("Description")?;
        for description in descriptions {
            let Some(label) = problems.text("description", Some(&description.text()?)) else {
                *refusals = crate::Refusal::Refused;
                continue;
            };
            let evaluated = description
                .attr("DateLastEvaluated")?
                .or(group.attr("DateLastEvaluated")?);
            let Some(attribution) = attribution(record, evaluated, None, kind, problems)? else {
                *refusals = crate::Refusal::Refused;
                continue;
            };
            let review = problems.text("review_status", group.value(&["ReviewStatus"])?.as_deref());
            let mut row_conditions = conditions.clone();
            if let Some(list) = group.child("ConditionList")? {
                for condition in super::detail::conditions(list, problems)? {
                    if !row_conditions.contains(&condition) {
                        row_conditions.push(condition);
                    }
                }
            }
            let detail = {
                let mut record = AssertionDetail::default();
                record.impact_therapies = problems.text(
                    "impact_therapies",
                    description.attr("DrugForTherapeuticAssertion")?.as_deref(),
                );
                record.impact_assertion_type = problems.text(
                    "impact_assertion_type",
                    description.attr("ClinicalImpactAssertionType")?.as_deref(),
                );
                record.impact_clinical_significance = problems.text(
                    "impact_clinical_significance",
                    description
                        .attr("ClinicalImpactClinicalSignificance")?
                        .as_deref(),
                );
                record.conditions_missing = kind == AssertionKind::Rcv && row_conditions.is_empty();
                record.conditions = row_conditions.into();
                record.references =
                    super::detail::classification_references(group, problems)?.into();
                record
            };
            rows.push(crate::assertion::row(
                kind,
                domain.clone(),
                label,
                attribution,
                subject.clone(),
                detail,
                review,
            ));
        }
    }
    Ok(rows)
}

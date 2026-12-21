//! Preserve ClinVar classification domains and submission provenance.
pub(super) use super::aggregate::{aggregate, has_classification};
use super::aggregate::{types, unlisted};
use crate::mapped::text;
use crate::xml_element::Element;
use biodata::{
    AssertionCondition, AssertionDetail, AssertionKind, Attribution, ClassificationType,
    VariantAssertion, VariantRef,
};

use biomcp_decode::BadReply;
use biomcp_types::Source;
/// ClinVar's element for each classification type BioData lists.
pub(super) const DOMAINS: [(&str, ClassificationType); 3] = [
    ("GermlineClassification", ClassificationType::Germline),
    ("SomaticClinicalImpact", ClassificationType::Somatic),
    (
        "OncogenicityClassification",
        ClassificationType::Oncogenicity,
    ),
];
pub(super) fn submission(
    record: Element<'_>,
    subject: VariantRef,
    problems: &mut crate::mapped::Problems,
    refusals: &mut crate::Refusal,
    evidence_only: bool,
) -> Result<Vec<VariantAssertion>, BadReply> {
    problems.record = None;
    let Some(accession) = record.child("ClinVarAccession")? else {
        problems.required::<()>("ClinVarAccession", None);
        *refusals = crate::Refusal::Refused;
        return Ok(Vec::new());
    };
    let class = record.child("Classification")?;
    let unclassified_record = evidence_only && !has_classification(class)?;
    if class.is_none() && !unclassified_record {
        return Ok(Vec::new());
    }
    let evaluated = class
        .map(|class| class.attr("DateLastEvaluated"))
        .transpose()?
        .flatten();
    let submitter = accession.attr("SubmitterName")?;
    let Some(attribution) = attribution(
        accession,
        evaluated,
        submitter,
        AssertionKind::Scv,
        problems,
    )?
    else {
        *refusals = crate::Refusal::Refused;
        return Ok(Vec::new());
    };
    if unclassified_record {
        let detail = super::detail::submission(record, None, problems)?;
        return Ok(vec![unclassified(
            AssertionKind::Scv,
            attribution,
            class,
            subject,
            detail,
            problems,
        )?]);
    }
    let class = class.ok_or(BadReply)?;
    let review = problems.text("review_status", class.value(&["ReviewStatus"])?.as_deref());
    classified_submission(
        record,
        class,
        attribution,
        subject,
        review,
        problems,
        refusals,
    )
}

fn classified_submission(
    record: Element<'_>,
    class: Element<'_>,
    attribution: Attribution,
    subject: VariantRef,
    review: Option<biodata::Text>,
    problems: &mut crate::mapped::Problems,
    refusals: &mut crate::Refusal,
) -> Result<Vec<VariantAssertion>, BadReply> {
    let mut rows = Vec::new();
    for (domain, value) in types(class)? {
        unlisted(&domain, problems);
        let label = value.value(&["Description"])?.unwrap_or(value.text()?);
        let Some(label) = problems.text("description", Some(&label)) else {
            *refusals = crate::Refusal::Refused;
            continue;
        };
        let mut detail = super::detail::submission(record, Some(value), problems)?;
        detail.impact_assertion_type = problems.text(
            "impact_assertion_type",
            value.attr("ClinicalImpactAssertionType")?.as_deref(),
        );
        detail.impact_clinical_significance = problems.text(
            "impact_clinical_significance",
            value.attr("ClinicalImpactClinicalSignificance")?.as_deref(),
        );
        detail.impact_therapies = problems.text(
            "impact_therapies",
            value.attr("DrugForTherapeuticAssertion")?.as_deref(),
        );
        detail.comments = class
            .children("Comment")?
            .iter()
            .map(|c| c.text())
            .collect::<Result<Vec<_>, _>>()?
            .iter()
            .filter_map(|s| problems.text("comments", Some(s)))
            .collect();
        rows.push(crate::assertion::row(
            AssertionKind::Scv,
            domain,
            label,
            attribution.clone(),
            subject.clone(),
            detail,
            review.clone(),
        ));
    }
    Ok(rows)
}
pub(super) fn unclassified_rcv(
    record: Element<'_>,
    group: Option<Element<'_>>,
    subject: VariantRef,
    conditions: Vec<AssertionCondition>,
    problems: &mut crate::mapped::Problems,
    refusals: &mut crate::Refusal,
) -> Result<Option<VariantAssertion>, BadReply> {
    let Some(attribution) = attribution(record, None, None, AssertionKind::Rcv, problems)? else {
        *refusals = crate::Refusal::Refused;
        return Ok(None);
    };
    let detail = {
        let mut record = AssertionDetail::default();
        record.conditions_missing = conditions.is_empty();
        record.conditions = conditions.into();
        record
    };
    unclassified(
        AssertionKind::Rcv,
        attribution,
        group,
        subject,
        detail,
        problems,
    )
    .map(Some)
}

fn unclassified(
    kind: AssertionKind,
    attribution: Attribution,
    group: Option<Element<'_>>,
    subject: VariantRef,
    detail: AssertionDetail,
    problems: &mut crate::mapped::Problems,
) -> Result<VariantAssertion, BadReply> {
    let review = group
        .map(|group| group.value(&["ReviewStatus"]))
        .transpose()?
        .flatten();
    Ok(crate::assertion::row(
        kind,
        ClassificationType::NoClassification,
        text("no classification provided")?,
        attribution,
        subject,
        detail,
        problems.text("review_status", review.as_deref()),
    ))
}

pub(super) fn attribution(
    record: Element<'_>,
    evaluated: Option<String>,
    submitter: Option<String>,
    kind: AssertionKind,
    problems: &mut crate::mapped::Problems,
) -> Result<Option<Attribution>, BadReply> {
    problems.record = None;
    let Some(id) = record.attr("Accession")? else {
        problems.required::<()>("Accession", None);
        return Ok(None);
    };
    problems.record = crate::mapped::record(&id);
    let version = record.attr("Version")?;
    let full = version
        .as_ref()
        .map_or_else(|| id.clone(), |v| format!("{id}.{v}"));
    let valid = |value: &str| match kind {
        AssertionKind::Vcv => value.parse::<biodata::VcvId>().is_ok(),
        AssertionKind::Rcv => value.parse::<biodata::RcvId>().is_ok(),
        AssertionKind::Scv => value.parse::<biodata::ScvId>().is_ok(),
        AssertionKind::Erepo => false,
    };
    if !valid(&full) {
        let field = if valid(&id) { "Version" } else { "Accession" };
        problems.required::<()>(field, None);
        return Ok(None);
    }
    Ok(Some({
        let mut record = Attribution::new(Source::ClinVar.text());
        record.record = Some(text(&id)?);
        record.version = problems.checked_text("version", version.as_deref());
        record.submitter = problems.text("submitter", submitter.as_deref());
        record.evaluated = evaluated.as_deref().map(biodata::PublisherDate::from_text);
        record.url = Some(text(&format!(
            "https://www.ncbi.nlm.nih.gov/clinvar/?term={full}"
        ))?);
        record
    }))
}

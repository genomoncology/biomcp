use biodata::{
    AssertionDetail, AssertionKind, Attribution, ClassificationType, FrameworkCode, Proposition,
    Statement, Term, Text, UnmappedAssertion, VariantAssertion, VariantRef,
};
/// Map only the reviewed source categories, retaining every other source label natively.
pub(crate) fn row(
    kind: AssertionKind,
    domain: ClassificationType,
    label: Text,
    attribution: Attribution,
    subject: VariantRef,
    detail: AssertionDetail,
    review: Option<Text>,
) -> VariantAssertion {
    let proposition = proposition(&domain, &label);
    let mut row = {
        let mut converted = VariantAssertion::new(kind, domain);
        converted.record = attribution.record.clone();
        converted.submitter = attribution.submitter.clone();
        converted.statement_unmapped = proposition.is_none();
        converted.detail = Some(detail);
        converted
    };
    if let Some(proposition) = proposition {
        let coding = acmg(&label, row.detail.as_ref());
        let clinvar = attribution.source.as_str() == "clinvar";
        let mut statement = Statement::new(
            subject.into(),
            proposition,
            {
                let mut record = Term::new(label);
                record.codings = coding.into_iter().collect();
                record
            },
            attribution,
        );
        statement.strength = review.map(|label| {
            let coding = clinvar
                .then(|| biodata::ReviewStatus::from_source_label(label.as_str()))
                .flatten()
                .map(FrameworkCode::ClinvarReviewStatus);
            {
                let mut record = Term::new(label);
                record.codings = coding.into_iter().collect();
                record
            }
        });
        if let Some(detail) = &row.detail {
            if detail.conditions.len() == 1 {
                statement.condition = detail.conditions.first().and_then(|c| c.concept());
            }
            if let [origin] = detail.distinct_origins().as_slice() {
                let label = (*origin).clone();
                statement.allele_origin = Some({
                    let coding = clinvar
                        .then(|| biodata::AlleleOrigin::from_source_label(label.as_str()))
                        .flatten()
                        .map(FrameworkCode::ClinvarAlleleOrigin);
                    {
                        let mut record = Term::new(label);
                        record.codings = coding.into_iter().collect();
                        record
                    }
                });
            }
            statement.citations = detail.supporting_pmids();
        }
        row.statement = Some(statement);
    } else {
        row.unmapped = Some({
            let mut record = UnmappedAssertion::new(attribution);
            record.classification = Some(label);
            record.review_status = review;
            record.conditions = row
                .detail
                .as_ref()
                .map(|d| d.conditions.clone())
                .unwrap_or_default();
            record
        });
    }
    row
}
/// Retain native document provenance without fabricating a missing conclusion.
pub(crate) fn missing(
    kind: AssertionKind,
    domain: ClassificationType,
    attribution: Attribution,
    detail: AssertionDetail,
) -> VariantAssertion {
    {
        let mut converted = VariantAssertion::new(kind, domain);
        converted.record = attribution.record.clone();
        converted.submitter = attribution.submitter.clone();
        converted.statement_unmapped = true;
        converted.unmapped = Some({
            let mut record = UnmappedAssertion::new(attribution);
            record.conditions = detail.conditions.clone();
            record
        });
        converted.detail = Some(detail);
        converted
    }
}
// Native category mapping follows NCBI's germline vocabulary and ClinGen GKM G.01.
// https://www.ncbi.nlm.nih.gov/clinvar/docs/clinsig/
// https://dataexchange.clinicalgenome.org/clinvar-gkm/profiles/classifications/
// Whole-label ASCII casing tolerance applies only to proposition selection.
fn proposition(domain: &ClassificationType, label: &Text) -> Option<Proposition> {
    match domain {
        ClassificationType::Somatic => Some(Proposition::ClinicalSignificance),
        ClassificationType::Oncogenicity => Some(Proposition::Oncogenicity),
        // A type ClinVar adds later has no reviewed proposition, so its wording stays unmapped.
        ClassificationType::Germline => match label.as_str().to_ascii_lowercase().as_str() {
            "pathogenic"
            | "likely pathogenic"
            | "uncertain significance"
            | "likely benign"
            | "benign"
            | "pathogenic/likely pathogenic"
            | "benign/likely benign"
            | "conflicting classifications of pathogenicity"
            | "pathogenic, low penetrance"
            | "likely pathogenic, low penetrance"
            | "established risk allele"
            | "likely risk allele"
            | "uncertain risk allele" => Some(Proposition::Pathogenicity),
            _ => None,
        },
        _ => None,
    }
}
fn acmg(label: &Text, detail: Option<&AssertionDetail>) -> Option<FrameworkCode> {
    let detail = detail?;
    if !detail.references.iter().any(|reference| {
        reference.role == biodata::SourceReferenceRole::Method
            && reference
                .method
                .as_ref()
                .is_some_and(|method| method.as_str() == "ACMG Guidelines, 2015")
            && reference
                .pmid()
                .is_some_and(|pmid| pmid.to_string() == "25741868")
    }) {
        return None;
    }
    use biodata::AcmgAmp2015Code as C;
    let code = match label.as_str() {
        "Pathogenic" => C::Pathogenic,
        "Likely pathogenic" => C::LikelyPathogenic,
        "Uncertain significance" => C::UncertainSignificance,
        "Likely benign" => C::LikelyBenign,
        "Benign" => C::Benign,
        _ => return None,
    };
    Some(FrameworkCode::AcmgAmp2015(code))
}

/// Keep the source's identifier, even when no PubMed link can be made from it.
pub(crate) fn reference(
    role: biodata::SourceReferenceRole,
    system: Option<Text>,
    id: Text,
    problems: &mut crate::mapped::Problems,
) -> biodata::SourceReference {
    use biodata::SourceReferenceSystem as System;
    let kind = match system
        .as_ref()
        .map(|system| system.as_str().to_ascii_lowercase())
        .as_deref()
    {
        Some("pubmed" | "pmid") => System::Pubmed,
        Some("doi") => System::Doi,
        Some("bookshelf" | "ncbibookshelf") => System::Bookshelf,
        _ => System::Other,
    };
    let mut reference = biodata::SourceReference::new(role, kind, id);
    if kind == System::Other {
        reference.system_name = system;
    }
    if kind == System::Pubmed && reference.pmid().is_none() {
        problems.required::<()>("references.id", None);
    }
    reference
}

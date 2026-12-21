//! Source record types outside the implemented routes and their available alternatives.
use crate::Outcome;
use biomcp_types::{Request, Source, Status};

pub(crate) const EXPRESSION: &str = "cBioPortal expression profiles are listed as metadata. \
    BioMCP has no route for their expression values.";
/// CLI route for exact GWAS Catalog study accessions.
pub const GWAS: &str = "GWAS Catalog studies use get gwas <GCST accession>.";
pub(crate) const HGNC_GROUPS: &str = "BioMCP has no route for HGNC gene group records.";
pub(crate) const CLINGEN_REGIONS: &str =
    "For ClinGen dosage regions, use search gene with --band, --region or an ISCA ID.";
pub(crate) const REACTOME: &str = "BioMCP has no standalone route for Reactome reactions. Pathway events lists reactions within a pathway.";
pub(crate) const COMPLEX_PORTAL: &str = "BioMCP has no route for non-human Complex Portal records.";
pub(crate) const WIKI_PATHWAYS: &str = "BioMCP has no route for non-human WikiPathways records.";
pub(crate) const WHO_VACCINES: &str = "BioMCP has no route for WHO prequalified vaccines.";
pub(crate) const OPEN_TARGETS: &str = "BioMCP has no route for Open Targets target or disease records. \
    Drug records can include mechanisms, targets and indication phases.";
pub(crate) const EMA_REFERRALS: &str = "BioMCP has no route for standalone EMA referral records. \
    Drug regulatory replies can include referral-derived decision dates.";
pub(crate) const VETERINARY_LABELS: &str =
    "BioMCP has no route for veterinary drug labels. This route reads human drug labels.";
pub(crate) const DE_NOVO: &str = "Use get diagnostic <DEN number> --source fda-510k for De Novo records present in the 510(k) dataset. \
    BioMCP has no route to the separate De Novo database.";
pub(crate) const GRANT: &str =
    "BioMCP has no route for publications or patents linked to NIH RePORTER grants.";
pub(crate) const ORCID: &str = "BioMCP has no route for ORCID employment or funding records.";
pub(crate) const PUBTATOR: &str =
    "BioMCP has no route for PubTator relations. Article annotations cover text-mined entities.";

/// Record scope text shared by source help and reply guidance.
pub fn descriptions() -> impl Iterator<Item = &'static str> {
    use biomcp_types::ErrorMessage;
    [
        EXPRESSION,
        GWAS,
        HGNC_GROUPS,
        CLINGEN_REGIONS,
        REACTOME,
        COMPLEX_PORTAL,
        WIKI_PATHWAYS,
        WHO_VACCINES,
        OPEN_TARGETS,
        EMA_REFERRALS,
        VETERINARY_LABELS,
        DE_NOVO,
        GRANT,
        ORCID,
        PUBTATOR,
        ErrorMessage::SnpediaNoRoute.as_str(),
        ErrorMessage::CpicAllelesNoRoute.as_str(),
        ErrorMessage::ClinpgxVariantKindNoRoute.as_str(),
        ErrorMessage::MeshDiseaseNoRoute.as_str(),
        ErrorMessage::SeerPrevalenceNoRoute.as_str(),
        biomcp_adapters::fda_pma::HUMANITARIAN_DEVICE_SCOPE,
        ErrorMessage::EuropePmcNonArticleNoRoute.as_str(),
        ErrorMessage::BookshelfNoRoute.as_str(),
    ]
    .into_iter()
}

pub(crate) fn explain(request: &Request, out: &mut Outcome) {
    let empty = out.status() == Status::Absent || out.page.as_ref().is_some_and(|p| p.total == 0);
    for source in &mut out.sources {
        for message in notes(request, source.source, empty) {
            source.guide(*message);
        }
    }
}

fn notes(request: &Request, source: Source, empty: bool) -> &'static [&'static str] {
    use biomcp_types::StudySection;
    match (request, source) {
        (Request::GetStudy(q), Source::Cbioportal)
            if matches!(
                q.section(),
                Some(StudySection::Profiles | StudySection::All)
            ) =>
        {
            &[EXPRESSION]
        }
        (Request::SearchGene(q), Source::Hgnc) if empty && q.query().is_some() => {
            &[HGNC_GROUPS, CLINGEN_REGIONS]
        }
        (Request::GetDiagnostic(q), Source::Fda510k) if q.record().as_str().starts_with("DEN") => {
            &[DE_NOVO]
        }
        (Request::SearchGrant(_), Source::NihReporter) => &[GRANT],
        (Request::GetArticle(_), Source::PubTator) => &[PUBTATOR],
        _ => &[],
    }
}

use biomcp_types::{DiseaseSection, SourceNotice};

/// Scope of Monarch's disease association sections.
pub fn disease_scope(section: Option<DiseaseSection>) -> Option<SourceNotice> {
    let message = match section {
        Some(DiseaseSection::Genes) => {
            "Monarch includes gene associations for descendant diseases."
        }
        Some(DiseaseSection::Phenotypes) => {
            "Monarch includes phenotype associations for descendant diseases and retains negated phenotype rows."
        }
        _ => return None,
    };
    Some(notice(message))
}

/// Scope of Monarch's reverse associations from a phenotype.
pub fn phenotype_scope() -> SourceNotice {
    notice("Monarch reads only direct links to this phenotype.")
}

fn notice(message: &str) -> SourceNotice {
    SourceNotice::RequestGuidance {
        data_date: None,
        message: message.into(),
        retry_after_seconds: None,
    }
}

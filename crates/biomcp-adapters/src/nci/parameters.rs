//! Encode typed trial filters as NCI's native search parameters.
use biodata::Text;
use biomcp_types::TrialSearch;

/// Exact native parameters. Repeated includes remain separate parameters.
pub fn parameters(query: &biomcp_types::ResolvedSearch<TrialSearch>) -> Vec<(String, String)> {
    let mut params = vec![
        ("size".into(), query.limit().to_string()),
        (
            "from".into(),
            query.next_page().map_or("0", Text::as_str).into(),
        ),
    ];
    for value in query.condition() {
        params.push((
            "diseases.nci_thesaurus_concept_id".into(),
            value.as_str().into(),
        ));
    }
    for country in query.country() {
        params.push(("sites.org_country".into(), country.to_string()));
    }
    if let Some(value) = query.keyword().first() {
        params.push(("keyword".into(), value.as_str().into()));
    }
    if let Some(name) = query.facility() {
        params.push(("sites.org_name".into(), name.as_str().into()));
    }
    if let Some(code) = query.biomarker_code() {
        params.push((
            "biomarkers.nci_thesaurus_concept_id".into(),
            code.to_string(),
        ));
    }
    if let Some(criterion) = query.biomarker_use() {
        params.push((
            "biomarkers.eligibility_criterion".into(),
            criterion.as_str().to_owned(),
        ));
    }
    if let Some(phase) = query.nci_phase() {
        params.push(("phase".into(), phase.as_str().into()));
    }
    if let Some(status) = query.nci_status() {
        params.push(("current_trial_status".into(), status.as_str().into()));
    }
    for field in [
        "nci_id",
        "nct_id",
        "brief_title",
        "current_trial_status",
        "phase",
        "diseases",
    ] {
        params.push(("include".into(), field.into()));
    }
    if query.biomarker_code().is_some() {
        params.push(("include".into(), "biomarkers".into()));
    }
    if query.facility().is_some() {
        params.push(("include".into(), "sites".into()));
    }
    params
}

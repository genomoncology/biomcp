//! Validate disease selectors before admission.
use super::numeric_id::{NumericDiseaseId, canonical_disease_id as canonical, obo_curie};
use super::{
    DiseaseGet, DiseaseId, DiseaseOntology, DiseaseSection, DiseaseSource, default_limit,
    get::GetFields, get_source,
};
use crate::{Text, query::gene::QueryInvalid};
impl TryFrom<GetFields> for DiseaseGet {
    type Error = QueryInvalid;
    fn try_from(mut v: GetFields) -> Result<Self, Self::Error> {
        let statistic = matches!(
            v.section,
            Some(DiseaseSection::Incidence | DiseaseSection::Survival)
        );
        if v.section_limit
            .is_some_and(|limit| !(1..=50).contains(&limit))
        {
            return Err(QueryInvalid::new(&["section_limit"]));
        }
        let validity = v.section == Some(DiseaseSection::GeneValidity);
        if !validity && v.source_title_prefix {
            return Err(QueryInvalid::new(&["section", "source_title_prefix"]));
        }
        if !validity && (v.classification.is_some() || v.submitter.is_some()) {
            return Err(QueryInvalid::new(&[
                "section",
                "classification",
                "submitter",
            ]));
        }
        if !(validity || orpha_id(v.id.as_str()) && v.section.is_none()) {
            v.source
                .get_or_insert_with(|| only_source(v.section).unwrap_or_else(get_source));
        }
        let source = v.source.unwrap_or_else(get_source);
        let id = get_id(&v, source, statistic, validity)?;
        // Name the ID, not the section word: prevalence is a valid section, and the message
        // names the one source that serves it.
        if v.section == Some(DiseaseSection::Prevalence) && source != DiseaseSource::Orphadata {
            return Err(QueryInvalid::new(&["id", "section"])
                .with_message(crate::ErrorMessage::DiseasePrevalenceSource));
        }
        if source == DiseaseSource::Orphadata
            && v.section != Some(DiseaseSection::Xrefs)
            && !match &id {
                DiseaseId::Concept(id) => orphadata_id(id.as_str()),
                id => matches!(id, DiseaseId::Name(_)),
            }
        {
            return Err(QueryInvalid::new(&["source", "id"])
                .with_message(crate::ErrorMessage::DiseasePrevalenceSource));
        }
        validate_selectors(&v, source)?;
        if source == DiseaseSource::Ols {
            // An OLS read looks the ID up in one ontology, so default to the one the ID names.
            v.ontology
                .get_or_insert_with(|| DiseaseOntology::of(id.as_str()).unwrap_or_default());
        }
        v.section_limit.get_or_insert(match (source, v.section) {
            (DiseaseSource::Monarch, Some(DiseaseSection::Genes)) => 2,
            (DiseaseSource::Monarch, Some(DiseaseSection::Phenotypes)) => 1,
            _ => default_limit(),
        });
        Ok(Self {
            record: v.id,
            fields: GetFields {
                id,
                source: v.source,
                ontology: v.ontology,
                section: v.section,
                section_limit: v.section_limit,
                section_offset: v.section_offset,
                sex: v.sex,
                race: v.race,
                age_range: v.age_range,
                dataset: v.dataset,
                period: v.period,
                interval: v.interval,
                classification: v.classification,
                submitter: v.submitter,
                source_title_prefix: v.source_title_prefix,
            },
        })
    }
}

/// The source of a section that only one source has.
fn only_source(section: Option<DiseaseSection>) -> Option<DiseaseSource> {
    let [only] = section?.sources() else {
        return None;
    };
    DiseaseSource::ALL
        .iter()
        .copied()
        .find(|source| source.source() == *only)
}

fn validate_selectors(v: &GetFields, source: DiseaseSource) -> Result<(), QueryInvalid> {
    if source != DiseaseSource::Seer
        && [
            &v.sex,
            &v.race,
            &v.age_range,
            &v.dataset,
            &v.period,
            &v.interval,
        ]
        .iter()
        .any(|v| v.is_some())
    {
        return Err(QueryInvalid::new(&[
            "source",
            "sex",
            "race",
            "age_range",
            "dataset",
            "period",
            "interval",
        ]));
    }
    if source != DiseaseSource::Ols && v.ontology.is_some() {
        return Err(QueryInvalid::new(&["source", "ontology"]));
    }
    if v.section != Some(DiseaseSection::Incidence) && v.period.is_some() {
        return Err(QueryInvalid::new(&["section", "period"]));
    }
    if v.section != Some(DiseaseSection::Survival) && v.interval.is_some() {
        return Err(QueryInvalid::new(&["section", "interval"]));
    }
    Ok(())
}

/// Orphadata reads an Orphanet code directly, or a MONDO or DOID concept through its Orphanet links.
fn orphadata_id(id: &str) -> bool {
    matches!(
        NumericDiseaseId::parse(id),
        Some(NumericDiseaseId::Orpha(_) | NumericDiseaseId::Mondo(_) | NumericDiseaseId::Doid(_))
    )
}

pub(super) fn orpha_id(id: &str) -> bool {
    matches!(
        NumericDiseaseId::parse(id),
        Some(NumericDiseaseId::Orpha(_))
    )
}

/// Bind the record to a SEER site, an ontology concept or a name, naming the real fault.
fn get_id(
    v: &GetFields<Text>,
    source: DiseaseSource,
    statistic: bool,
    validity: bool,
) -> Result<DiseaseId, QueryInvalid> {
    if validity {
        if v.source_title_prefix {
            return Ok(DiseaseId::CurationName(v.id.clone()));
        }
        let concept = canonical(v.id.as_str()).parse();
        return Ok(concept.map_or_else(
            |_| DiseaseId::CurationName(v.id.clone()),
            DiseaseId::Concept,
        ));
    }
    Ok(if source == DiseaseSource::Seer {
        if statistic && v.id.as_str().contains(':') {
            // SEER is the right source; the ontology ID is the fault.
            return Err(QueryInvalid::new(&["id", "source", "section"])
                .with_message(crate::ErrorMessage::DiseaseStatistic));
        }
        if !statistic || v.id.as_str().trim().is_empty() || v.id.as_str().contains(':') {
            return Err(QueryInvalid::new(&["source", "id", "section"]));
        }
        DiseaseId::SeerSite(v.id.clone())
    } else {
        if statistic {
            return Err(QueryInvalid::new(&["source", "id", "section"])
                .with_message(crate::ErrorMessage::DiseaseStatistic));
        }
        match canonical(v.id.as_str()).parse() {
            Ok(id) => DiseaseId::Concept(id),
            // A name opens a MONDO disease, so it goes with no other ontology. An ID in another
            // spelling, such as MONDO_0005105, is refused here and read again as its CURIE.
            Err(_)
                if !v.id.as_str().trim().is_empty()
                    && obo_curie(v.id.as_str().trim())
                        .parse::<biodata::Curie>()
                        .is_err()
                    && matches!(v.ontology, None | Some(DiseaseOntology::Mondo)) =>
            {
                DiseaseId::Name(v.id.clone())
            }
            Err(_) => return Err(QueryInvalid::new(&["source", "id", "section"])),
        }
    })
}

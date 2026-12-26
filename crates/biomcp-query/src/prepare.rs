//! Capability and selector checks run before transport admission.
use crate::Action;
use biomcp_types::{DiseaseSection, DiseaseSource, ErrorMessage, Request, UsageError};
impl Action {
    /// Prepare source selectors and preserve existing usage refusal envelopes.
    pub fn prepare(self) -> Result<Self, UsageError> {
        let action = prepare_disease(self).map_err(selector_error)?;
        drug_selector(&action)?;
        crate::drug::section_name::check(&action)?;
        if let Some(error) = unsupported(&action) {
            return Err(error);
        }
        Ok(action)
    }
}
fn disease_unsupported(action: &Action) -> bool {
    match action {
        Action::Run {
            request: Request::SearchDisease(q),
            ..
        } => !search_supported(q.source()),
        Action::Run {
            request: Request::GetDisease(q),
            ..
        } => {
            q.validity_sources().is_none() && !get_supported(q.source(), q.section(), routed_id(q))
        }
        _ => false,
    }
}
fn search_supported(source: DiseaseSource) -> bool {
    matches!(
        source,
        DiseaseSource::Ols | DiseaseSource::Seer | DiseaseSource::Hpo
    )
}
/// The ID the source check reads. A name opens a MONDO disease, so any MONDO ID stands for it.
fn routed_id(query: &biomcp_types::DiseaseGet) -> &str {
    match query.id() {
        biomcp_types::DiseaseId::Name(_) => "MONDO:0000001",
        id => id.as_str(),
    }
}
/// Whether this source serves the ID and section, so a refusal never offers a source that would come back
/// not found. OLS holds only its own ontologies' IDs.
pub(crate) fn get_supported(
    source: DiseaseSource,
    section: Option<DiseaseSection>,
    id: &str,
) -> bool {
    match source {
        DiseaseSource::Ols => {
            biomcp_types::DiseaseOntology::of(id).is_some()
                && matches!(
                    section,
                    None | Some(DiseaseSection::Synonyms | DiseaseSection::Xrefs)
                )
        }
        DiseaseSource::MyDisease => {
            biomcp_adapters::mydisease::supported_id(id)
                && matches!(
                    section,
                    None | Some(
                        DiseaseSection::Synonyms
                            | DiseaseSection::Xrefs
                            | DiseaseSection::Hierarchy
                    )
                )
        }
        // Monarch holds MONDO IDs; another ID is read through the MONDO record that cross-references it.
        DiseaseSource::Monarch => {
            biomcp_adapters::mydisease::supported_id(id)
                && matches!(
                    section,
                    Some(DiseaseSection::Genes | DiseaseSection::Phenotypes)
                )
        }
        DiseaseSource::Seer => matches!(
            section,
            Some(DiseaseSection::Incidence | DiseaseSection::Survival)
        ),
        DiseaseSource::Hpo => false,
        DiseaseSource::Orphadata => match section {
            Some(DiseaseSection::Prevalence) => true,
            Some(DiseaseSection::Xrefs) => biomcp_adapters::orphadata::orpha_code(id).is_some(),
            _ => false,
        },
        DiseaseSource::ClinGen | DiseaseSource::Gencc => {
            section == Some(DiseaseSection::GeneValidity)
        }
    }
}
/// Every disease section, in declaration order.
const DISEASE_SECTIONS: [DiseaseSection; 9] = [
    DiseaseSection::Synonyms,
    DiseaseSection::Xrefs,
    DiseaseSection::Hierarchy,
    DiseaseSection::Genes,
    DiseaseSection::Phenotypes,
    DiseaseSection::Incidence,
    DiseaseSection::Survival,
    DiseaseSection::Prevalence,
    DiseaseSection::GeneValidity,
];
/// A source that serves only named sections, read without one: the sections it serves.
fn disease_sections(action: &Action) -> Option<UsageError> {
    let Action::Run {
        request: Request::GetDisease(q),
        ..
    } = action
    else {
        return None;
    };
    if q.section().is_some() {
        return None;
    }
    let values = DISEASE_SECTIONS
        .into_iter()
        .filter(|section| get_supported(q.source(), Some(*section), routed_id(q)))
        .map(|section| section.as_str().parse())
        .collect::<Result<Vec<biodata::Text>, _>>();
    let values = match values {
        Ok(values) if !values.is_empty() => values,
        _ => return None,
    };
    Some(UsageError::Arguments(biomcp_types::UsageArguments {
        argument: Some("section".into()),
        message: Some(match q.source() {
            DiseaseSource::Orphadata if values.len() > 1 => ErrorMessage::DiseaseOrphaSection,
            DiseaseSource::Orphadata => ErrorMessage::DiseaseOrphadataSection,
            DiseaseSource::Monarch => ErrorMessage::DiseaseMonarchSection,
            _ => ErrorMessage::ArgumentMissing,
        }),
        valid_values: Some(values.into()),
        next: vec![biomcp_types::Step {
            kind: biomcp_types::StepKind::Configure,
            args: ["help", "get", "disease"].map(Into::into).into(),
            options: Default::default(),
        }],
    }))
}
/// The sources that serve this disease request, named on `--source`; a source read without
/// the section it needs names the section instead.
fn disease_sources(action: &Action) -> UsageError {
    if let Action::Run {
        request: Request::GetDisease(q),
        ..
    } = action
        && let Ok(id) = q.id().as_str().parse::<biodata::HpId>()
    {
        return UsageError::Arguments(biomcp_types::UsageArguments {
            argument: Some("id".into()),
            message: None,
            valid_values: None,
            next: vec![biomcp_types::Step {
                kind: biomcp_types::StepKind::Configure,
                args: ["get", "phenotype", id.as_str()].map(Into::into).into(),
                options: Default::default(),
            }],
        });
    }
    if let Some(sections) = disease_sections(action) {
        return sections;
    }
    let (path, accepted): ([&str; 2], Vec<DiseaseSource>) = match action {
        Action::Run {
            request: Request::SearchDisease(_),
            ..
        } => (
            ["search", "disease"],
            DiseaseSource::ALL
                .iter()
                .copied()
                .filter(|source| search_supported(*source))
                .collect(),
        ),
        Action::Run {
            request: Request::GetDisease(q),
            ..
        } => (
            ["get", "disease"],
            DiseaseSource::ALL
                .iter()
                .copied()
                .filter(|source| get_supported(*source, q.section(), routed_id(q)))
                .collect(),
        ),
        _ => return UsageError::argument("--source".into()),
    };
    let values = accepted
        .iter()
        .map(|source| source.as_str().parse())
        .collect::<Result<Vec<biodata::Text>, _>>();
    let values = match values {
        Ok(values) => values,
        Err(_) => return UsageError::argument("--source".into()),
    };
    let message = match action {
        Action::Run {
            request: Request::GetDisease(q),
            ..
        } if !values.is_empty() => Some(match q.section() {
            Some(DiseaseSection::Genes) => ErrorMessage::DiseaseGenesSource,
            Some(DiseaseSection::Phenotypes) => ErrorMessage::DiseasePhenotypesSource,
            _ => ErrorMessage::DiseaseGetSource,
        }),
        _ => None,
    };
    UsageError::Arguments(biomcp_types::UsageArguments {
        argument: Some("--source".into()),
        message,
        valid_values: (!values.is_empty()).then(|| values.into()),
        next: vec![biomcp_types::Step {
            kind: biomcp_types::StepKind::Configure,
            args: ["help", path[0], path[1]].map(Into::into).into(),
            options: Default::default(),
        }],
    })
}
fn prepare_disease(action: Action) -> Result<Action, biomcp_adapters::seer::SelectorError> {
    if let Action::Run {
        request: Request::GetDisease(query),
        fresh,
    } = action
    {
        let biomcp_types::DiseaseId::SeerSite(id) = query.id() else {
            return Ok(Action::Run {
                request: Request::GetDisease(query),
                fresh,
            });
        };
        let selection = biomcp_adapters::seer::selection(&query, id)?;
        let query = query
            .with_demographics(selection.sex, selection.race, selection.age_range)
            .map_err(|_| biomcp_adapters::seer::SelectorError {
                selectors: vec![biomcp_adapters::seer::Selector::Sex],
            })?;
        return Ok(Action::Run {
            request: Request::GetDisease(query),
            fresh,
        });
    }
    Ok(action)
}
pub(crate) fn selector_error(error: biomcp_adapters::seer::SelectorError) -> UsageError {
    let values = error
        .selectors
        .iter()
        .flat_map(|selector| {
            selector.valid_codes().iter().map(|code| {
                if error.selectors.len() == 1 {
                    (*code).to_string()
                } else {
                    format!("{} {}", selector.flag(), code)
                }
            })
        })
        .map(|code| code.parse())
        .collect::<Result<Vec<biodata::Text>, _>>();
    let Ok(values) = values else {
        return UsageError::arguments();
    };
    UsageError::SourceSelector {
        source: biomcp_types::Source::Seer,
        message: biomcp_types::ErrorMessage::SourceSelector,
        option: error
            .selectors
            .iter()
            .map(|s| s.flag())
            .collect::<Vec<_>>()
            .join(", ")
            .into(),
        valid_values: values.into(),
        next: vec![biomcp_types::Step {
            kind: biomcp_types::StepKind::Disambiguate,
            args: ["search", "disease", "--source", "seer"]
                .map(Into::into)
                .into(),
            options: Default::default(),
        }],
    }
}
fn unsupported(action: &Action) -> Option<UsageError> {
    if let Action::Run {
        request: Request::GetCellLine(q),
        ..
    } = action
        && matches!(q.id(), biomcp_types::CellLineInput::Source(id) if biomcp_adapters::cellosaurus::native_database(id).is_none())
    {
        return Some(UsageError::argument("id".into()));
    }
    if let Action::Run {
        request: Request::GetCellLine(query),
        ..
    } = action
        && query.section() == Some(biomcp_types::CellLineSection::All)
        && (query.section_limit().is_some() || query.section_offset() != 0)
    {
        let id = match query.id() {
            biomcp_types::CellLineInput::Accession(id) => id.to_string(),
            biomcp_types::CellLineInput::Source(id) => id.to_string(),
        };
        let valid_values = match [
            biomcp_types::CellLineSection::Names,
            biomcp_types::CellLineSection::Identity,
            biomcp_types::CellLineSection::Xrefs,
            biomcp_types::CellLineSection::Variants,
            biomcp_types::CellLineSection::Chembl,
        ]
        .into_iter()
        .map(|section| section.as_str().parse())
        .collect::<Result<Vec<biodata::Text>, _>>()
        {
            Ok(values) if !values.is_empty() => Some(values.into()),
            _ => None,
        };
        return Some(UsageError::Arguments(biomcp_types::UsageArguments {
            argument: Some("section".into()),
            message: Some(biomcp_types::ErrorMessage::CellLineAllPaging),
            valid_values,
            next: vec![biomcp_types::Step {
                kind: biomcp_types::StepKind::Configure,
                args: ["get", "cell-line", id.as_str(), "all"]
                    .map(Into::into)
                    .into(),
                options: Default::default(),
            }],
        }));
    }
    if disease_unsupported(action) {
        return Some(disease_sources(action));
    }
    if let Action::Run {
        request: Request::SearchTrial(q),
        ..
    } = action
    {
        if q.nci_disease_invalid() {
            return Some(UsageError::NciDiseaseError);
        }
        if let Some(option) = q.unsupported() {
            let source = if q.source() == biomcp_types::TrialSource::Nci {
                biomcp_types::Source::Nci
            } else {
                biomcp_types::Source::ClinicalTrialsGov
            };
            return Some(UsageError::UnsupportedTrialFilter { source, option });
        }
    }

    if let Action::Run {
        request: Request::SearchArticle(query),
        ..
    } = action
        && let Some(usage) = crate::article::usage_error(query)
    {
        return Some(usage);
    }
    None
}

fn drug_selector(action: &Action) -> Result<(), UsageError> {
    let (query, batch_inputs): (biomcp_types::DrugGet, Option<&[biodata::Text]>) = match action {
        Action::Run {
            request: Request::GetDrug(query),
            ..
        } => (query.clone(), None),
        Action::Run {
            request: Request::GetDrugBatch(batch),
            ..
        } => match batch.item_request(0) {
            Ok(Request::GetDrug(query)) => (query, Some(batch.input())),
            _ => return Ok(()),
        },
        _ => return Ok(()),
    };
    if query.supports_sections() {
        return Ok(());
    }
    let label_only = query.sections() == [biomcp_types::DrugSection::Label];
    let implicit = query.is_implicit_source();
    let defaulted = query.source() == biomcp_types::DrugSource::Mychem;
    let unique_sections = dedup_drug_sections(query.sections());
    let serving: Vec<biomcp_types::DrugSource> =
        if !label_only && (implicit || (defaulted && unique_sections.len() == 1)) {
            biomcp_types::DrugSource::ALL
                .into_iter()
                .filter(|source| {
                    unique_sections
                        .iter()
                        .all(|section| source.sections().contains(section))
                })
                .collect()
        } else {
            Vec::new()
        };
    if implicit && unique_sections.len() > 1 && serving.is_empty() {
        return Err(drug_sections_incompatible(
            batch_inputs,
            query.input(),
            &unique_sections,
        ));
    }
    if implicit && !serving.is_empty() {
        return drug_implicit_sources(batch_inputs, query.input(), &unique_sections, &serving);
    }
    drug_explicit_source_selector(&query, batch_inputs, &unique_sections, &serving, label_only)
}

fn drug_sections_incompatible(
    batch_inputs: Option<&[biodata::Text]>,
    input: &biodata::Text,
    sections: &[biomcp_types::DrugSection],
) -> UsageError {
    let mut next = Vec::new();
    for &section in sections {
        let section_name = <&str>::from(section);
        for source in biomcp_types::DrugSource::ALL {
            if source.sections().contains(&section) {
                next.push(drug_selector_step(
                    batch_inputs,
                    input,
                    &[section_name],
                    source.as_str(),
                ));
            }
        }
    }
    next.push(drug_help_step());
    UsageError::Arguments(biomcp_types::UsageArguments {
        argument: Some("section".into()),
        message: Some(biomcp_types::ErrorMessage::DrugSectionsIncompatible),
        valid_values: None,
        next,
    })
}

fn drug_implicit_sources(
    batch_inputs: Option<&[biodata::Text]>,
    input: &biodata::Text,
    sections: &[biomcp_types::DrugSection],
    serving: &[biomcp_types::DrugSource],
) -> Result<(), UsageError> {
    let values = serving
        .iter()
        .map(|source| source.as_str().parse())
        .collect::<Result<Vec<biodata::Text>, _>>()
        .map_err(|_| UsageError::argument("source".into()))?;
    let section_names: Vec<&str> = sections
        .iter()
        .map(|&section| <&str>::from(section))
        .collect();
    let next = serving
        .iter()
        .map(|source| drug_selector_step(batch_inputs, input, &section_names, source.as_str()))
        .chain([drug_help_step()])
        .collect();
    Err(UsageError::Arguments(biomcp_types::UsageArguments {
        argument: Some("source".into()),
        message: Some(biomcp_types::ErrorMessage::SourceSelector),
        valid_values: Some(values.into()),
        next,
    }))
}

fn drug_explicit_source_selector(
    query: &biomcp_types::DrugGet,
    batch_inputs: Option<&[biodata::Text]>,
    sections: &[biomcp_types::DrugSection],
    serving: &[biomcp_types::DrugSource],
    label_only: bool,
) -> Result<(), UsageError> {
    let (option, values) = if label_only {
        (
            "source",
            ["openfda-label", "ema"]
                .into_iter()
                .map(str::parse)
                .collect::<Result<Vec<biodata::Text>, _>>(),
        )
    } else if !serving.is_empty() {
        (
            "source",
            serving
                .iter()
                .map(|source| source.as_str().parse())
                .collect::<Result<Vec<biodata::Text>, _>>(),
        )
    } else {
        (
            "section",
            query
                .source()
                .sections()
                .iter()
                .map(|section| <&str>::from(*section).parse())
                .collect::<Result<Vec<biodata::Text>, _>>(),
        )
    };
    let values = values.map_err(|_| UsageError::argument(option.into()))?;
    let message = if query.source() == biomcp_types::DrugSource::Drugsfda
        && query.sections() == [biomcp_types::DrugSection::Regulatory]
    {
        biomcp_types::ErrorMessage::DrugFdaRegulatorySection
    } else {
        biomcp_types::ErrorMessage::SourceSelector
    };
    let section_names: Vec<&str> = sections
        .iter()
        .map(|&section| <&str>::from(section))
        .collect();
    Err(UsageError::SourceSelector {
        source: query.source().source(),
        message,
        option: option.into(),
        valid_values: values.into(),
        next: serving
            .iter()
            .filter(|_| option == "source" && !label_only)
            .map(|source| {
                drug_selector_step(batch_inputs, query.input(), &section_names, source.as_str())
            })
            .chain([drug_help_step()])
            .collect(),
    })
}

fn drug_help_step() -> biomcp_types::Step {
    biomcp_types::Step {
        kind: biomcp_types::StepKind::Configure,
        args: ["help", "get", "drug"].map(Into::into).into(),
        options: Default::default(),
    }
}

fn dedup_drug_sections(sections: &[biomcp_types::DrugSection]) -> Vec<biomcp_types::DrugSection> {
    let mut unique = Vec::with_capacity(sections.len());
    for &section in sections {
        if !unique.contains(&section) {
            unique.push(section);
        }
    }
    unique
}

fn drug_selector_step(
    batch_inputs: Option<&[biodata::Text]>,
    input: &biodata::Text,
    sections: &[&str],
    source: &str,
) -> biomcp_types::Step {
    let mut args: Vec<Box<str>> = vec!["get".into(), "drug".into()];
    if let Some(inputs) = batch_inputs {
        args.extend(inputs.iter().map(|id| id.as_str().into()));
    } else {
        args.push(input.as_str().into());
    }
    args.extend(sections.iter().map(|&section| section.into()));
    args.extend(["--source".into(), source.into()]);
    biomcp_types::Step {
        kind: biomcp_types::StepKind::Configure,
        args: args.into(),
        options: Default::default(),
    }
}

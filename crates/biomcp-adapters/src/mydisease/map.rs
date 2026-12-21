use super::native;
use biodata::{Attribution, Curie, Disease, DiseaseConcept};
use biomcp_decode::BadReply;

fn attribution(id: &Curie, source: &str, version: Option<u64>) -> Result<Attribution, BadReply> {
    Ok({
        let mut record = Attribution::new(crate::mapped::text(source)?);
        record.record = Some(crate::mapped::text(&id.to_string())?);
        record.version = version
            .map(|v| crate::mapped::text(&v.to_string()))
            .transpose()?;
        record.url = Some(crate::mapped::text(&format!(
            "https://mydisease.info/v1/disease/{id}"
        ))?);
        record
    })
}
/// The disease the returned component states; the public conversion and the annotation share it.
pub(super) fn disease(record: &native::Record) -> Result<Disease, BadReply> {
    let primary = record
        .components
        .iter()
        .find(|c| c.id == record.returned_id)
        .ok_or(BadReply)?;
    Ok({
        let mut record = Disease::new(
            {
                let mut record = DiseaseConcept::default();
                record.id = Some(primary.id.clone());
                record.label = primary.label.clone();
                record
            },
            attribution(&record.returned_id, "mydisease", record.version)?,
        );
        record.definition = primary.definition.clone();
        record.obsolete = primary.obsolete;
        record.consider = primary.consider.clone();
        record.replaced_by = primary.replaced_by.clone();
        record
    })
}
fetch! {
use super::Annotation;
pub(super) use super::labels::labels;
use crate::Mapped;
use biodata::{DiseaseEndpoint, DiseaseRelation, DiseaseSynonym};
use biomcp_fetch::{InputError, RequestError};
use biomcp_types::{ComponentLabel, ComponentTerms, DiseaseCard, DiseaseSection, Source};
fn terms(components: &[native::Component]) -> Result<Box<[ComponentLabel]>, RequestError> {
    components
        .iter()
        .map(|value| {
            let component = crate::disease_sources::components::get(Source::MyDisease, value.name)
                .ok_or(InputError::Serialization)?;
            Ok(ComponentLabel {
                component: crate::mapped::text(component.name)
                    .map_err(|_| RequestError::Input(InputError::Serialization))?,
                terms: ComponentTerms {
                    usage: component.terms.usage,
                    name: crate::mapped::text(component.terms.name)
                        .map_err(|_| RequestError::Input(InputError::Serialization))?,
                    url: crate::mapped::text(component.terms.url)
                        .map_err(|_| RequestError::Input(InputError::Serialization))?,
                },
            })
        })
        .collect()
}
fn component_id(component: &native::Component) -> &str {
    if component.name == "doid" {
        "disease_ontology"
    } else {
        component.name
    }
}
fn predicate(component: &native::Component, field: &str) -> Result<Curie, RequestError> {
    format!("mydisease:{}.{field}", component_id(component))
        .parse()
        .map_err(|_| InputError::Serialization.into())
}
fn endpoint(component: &native::Component) -> DiseaseEndpoint {
    {
        let mut record = DiseaseEndpoint::new(component.id.clone());
        record.label = component.label.clone();
        record
    }
}
fn xref_id(value: &native::Reference) -> Option<Curie> {
    let prefix = value.field.to_ascii_uppercase();
    let native = value.value.as_str();
    if native
        .split_once(':')
        .is_some_and(|(p, _)| p.eq_ignore_ascii_case(&prefix))
    {
        native.parse().ok()
    } else {
        format!("{prefix}:{native}").parse().ok()
    }
}
pub(super) fn annotation(
    requested_id: Curie,
    record: native::Record,
) -> Result<Mapped<Annotation>, RequestError> {
    let disease = disease(&record).map_err(|_| InputError::Serialization)?;
    let mut mapped = Mapped {
        refusals: crate::Refusal::None,
        value: Annotation {
            card: DiseaseCard {
                requested_id: requested_id.clone(),
                returned_id: record.returned_id.clone(),
                alias: None,
                disease,
                sections: Box::default(),
                components: terms(&record.components)?,
            },
            synonyms: Vec::new(),
            xrefs: Vec::new(),
            parents: Vec::new(),
        },
        problems: record.problems,
    };
    for component in &record.components {
        mapped.problems.extend(component.problems.iter().cloned());
        rows(component, &mut mapped)?;
    }
    let value = &mut mapped.value;
    if requested_id != record.returned_id {
        // The alias is the MONDO cross-reference row that resolved the requested identifier.
        let (field, spelling) =
            super::xref(requested_id.as_str()).ok_or(InputError::Serialization)?;
        let predicate = format!("mydisease:mondo.xrefs.{field}");
        value.card.alias = value
            .xrefs
            .iter()
            .find(|r| {
                r.subject.id == record.returned_id
                    && r.object.id.as_str().eq_ignore_ascii_case(&spelling)
                    && r.predicate.as_str() == predicate
            })
            .cloned();
        if value.card.alias.is_none() {
            return Err(InputError::Serialization.into());
        }
    }
    value.card.sections = [
        (!value.synonyms.is_empty(), DiseaseSection::Synonyms),
        (!value.xrefs.is_empty(), DiseaseSection::Xrefs),
        (!value.parents.is_empty(), DiseaseSection::Hierarchy),
    ]
    .into_iter()
    .filter_map(|(present, section)| present.then_some(section))
    .collect();
    Ok(mapped)
}
fn rows(
    component: &native::Component,
    mapped: &mut Mapped<Annotation>,
) -> Result<(), RequestError> {
    let attribution = attribution(&component.id, component.name, None)
        .map_err(|_| RequestError::Input(InputError::Serialization))?;
    let synonym_field = if component.name == "doid" {
        "synonyms"
    } else {
        "synonym"
    };
    let mut problems = crate::mapped::Problems {
        source: Source::MyDisease,
        record: crate::mapped::record(&component.id),
        list: Vec::new(),
    };
    for value in &component.synonyms {
        let field = format!("{synonym_field}.{}", value.field);
        let scope = problems.optional(
            &format!("{}.{}", component_id(component), field),
            Some(predicate(component, &field)),
        );
        let row = {
            let mut record = DiseaseSynonym::new(value.value.clone(), attribution.clone());
            record.scope = scope;
            record
        };
        // One row per distinct text; the first row keeps it and later rows are listed with it.
        let text = row.value.as_str().to_lowercase();
        match mapped
            .value
            .synonyms
            .iter_mut()
            .find(|item| item.synonym.value.as_str().to_lowercase() == text)
        {
            Some(item) => {
                let mut also = std::mem::take(&mut item.also_stated_by).into_vec();
                also.push(row);
                item.also_stated_by = also.into();
            }
            None => mapped.value.synonyms.push(row.into()),
        }
    }
    mapped.problems.extend(problems.list);
    for value in &component.xrefs {
        let Some(id) = xref_id(value) else {
            crate::mapped::push_problem(
                &mut mapped.problems,
                Source::MyDisease,
                crate::mapped::record(&component.id),
                &format!("{}.xrefs.{}", component_id(component), value.field),
            );
            continue;
        };
        mapped.value.xrefs.push(DiseaseRelation::new(
            endpoint(component),
            predicate(component, &format!("xrefs.{}", value.field))?,
            DiseaseEndpoint::new(id),
            attribution.clone(),
        ));
    }
    for id in &component.parents {
        mapped.value.parents.push(DiseaseRelation::new(
            endpoint(component),
            predicate(component, "parents")?,
            DiseaseEndpoint::new(id.clone()),
            attribution.clone(),
        ));
    }
    Ok(())
}
}

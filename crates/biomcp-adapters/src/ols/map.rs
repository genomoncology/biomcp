use super::raw;
use crate::mapped::{Problems, record as record_text};
use crate::raw::Field;
use biodata::{Attribution, Curie, Error, Text};
use biodata::{Disease, DiseaseConcept};
use biomcp_decode::BadReply;
use biomcp_types::{DiseaseOntology, Source};
fetch! {
use super::{Record, xrefs};
use crate::Mapped;
use biodata::DiseaseSynonym;
use biomcp_fetch::{InputError, RequestError};
use biomcp_types::{ComponentLabel, ComponentTerms, DiseaseCard, DiseaseSection};
}
pub(super) fn attribution(
    id: Option<&Curie>,
    iri: Option<Text>,
    ontology: DiseaseOntology,
) -> Result<Attribution, BadReply> {
    Ok({
        let mut record = Attribution::new(crate::mapped::text(ontology.as_str())?);
        record.record = id.and_then(record_text);
        record.url = iri;
        record
    })
}

fetch! {
/// Reviewed component terms remain separate from transport service terms.
pub fn components(ontology: DiseaseOntology) -> Result<Box<[ComponentLabel]>, RequestError> {
    let component = crate::disease_sources::components::get(Source::Ols, ontology.as_str())
        .ok_or(InputError::Serialization)?;
    Ok(vec![ComponentLabel {
        component: crate::mapped::text(component.name)
            .map_err(|_| RequestError::Input(InputError::Serialization))?,
        terms: ComponentTerms {
            usage: component.terms.usage,
            name: crate::mapped::text(component.terms.name)
                .map_err(|_| RequestError::Input(InputError::Serialization))?,
            url: crate::mapped::text(component.terms.url)
                .map_err(|_| RequestError::Input(InputError::Serialization))?,
        },
    }]
    .into())
}
}
/// The term's label and the attribution every row from it carries.
fn identity(
    term: &raw::Term,
    ontology: DiseaseOntology,
    problems: &mut Problems,
) -> Result<(Option<Text>, Attribution), BadReply> {
    let iri = problems.optional(
        "iri",
        term.iri.as_ref().map(|v| match v {
            Field::Value(v) => Ok(v.clone()),
            Field::Invalid(_) => Err(()),
        }),
    );
    let label = problems.optional(
        "label",
        term.label.as_ref().map(|v| match v {
            Field::Value(v) => Ok(v.clone().into()),
            Field::Invalid(_) => Err(()),
        }),
    );
    Ok((label, attribution(Some(&term.obo_id), iri, ontology)?))
}
/// The disease one term states; the public conversion and the disease get share it.
fn disease(
    term: raw::Term,
    label: Option<Text>,
    attribution: Attribution,
    problems: &mut Problems,
) -> Disease {
    let consider = term.annotation.as_ref().and_then(|value| match value {
        Field::Value(annotation) => ids(
            array(
                annotation.consider.as_ref(),
                "annotation.consider",
                problems,
            ),
            "annotation.consider",
            problems,
            iri_id,
        ),
        Field::Invalid(_) => {
            problems.required::<()>("annotation", None);
            None
        }
    });
    let replaced_by = problems
        .field("term_replaced_by", term.term_replaced_by)
        .and_then(|values| {
            ids(&values.values(), "term_replaced_by", problems, |id| {
                iri_id(id).or_else(|_| short_form_id(id))
            })
        });
    let definition = definition(term.description.as_ref(), problems);
    {
        let mut record = Disease::new(
            {
                let mut record = DiseaseConcept::default();
                record.id = Some(term.obo_id);
                record.label = label;
                record
            },
            attribution,
        );
        record.definition = definition;
        record.obsolete = problems.field("is_obsolete", term.is_obsolete);
        record.consider = consider;
        record.replaced_by = replaced_by;
        record
    }
}
/// Map one saved term reply's term, which names its own ontology.
pub(super) fn term_disease(term: raw::Term) -> Result<Disease, BadReply> {
    let ontology = DiseaseOntology::try_from(term.ontology_name.clone()).map_err(|_| BadReply)?;
    let mut problems = Problems {
        source: Source::Ols,
        record: record_text(&term.obo_id),
        list: Vec::new(),
    };
    let (label, attribution) = identity(&term, ontology, &mut problems)?;
    Ok(disease(term, label, attribution, &mut problems))
}
fetch! {
pub(super) fn record(
    mut term: raw::Term,
    ontology: DiseaseOntology,
) -> Result<Record, RequestError> {
    let mut problems = Problems {
        source: Source::Ols,
        record: record_text(&term.obo_id),
        list: Vec::new(),
    };
    let (label, attribution) =
        identity(&term, ontology, &mut problems).map_err(|_| InputError::Serialization)?;
    let synonyms = synonyms(&term, &attribution);
    let xrefs = xrefs::map(&mut term, &attribution)?;
    let mut sections = Vec::new();
    if !synonyms.value.is_empty() {
        sections.push(DiseaseSection::Synonyms);
    }
    if !xrefs.value.is_empty() {
        sections.push(DiseaseSection::Xrefs);
    }
    let id = term.obo_id.clone();
    let disease = disease(term, label, attribution, &mut problems);
    Ok(Record {
        card: DiseaseCard {
            requested_id: id.clone(),
            returned_id: id,
            alias: None,
            disease,
            sections: sections.into(),
            components: components(ontology)?,
        },
        synonyms,
        xrefs,
        problems: problems.list,
    })
}
}
fn definition(
    values: Option<&Field<Vec<Field<crate::native_text::NativeText>>>>,
    problems: &mut Problems,
) -> Option<Text> {
    let descriptions: Vec<_> = array(values, "description", problems)
        .iter()
        .filter_map(|value| match value {
            Field::Value(v) => Some(v.as_str()),
            Field::Invalid(_) => {
                problems.required::<()>("description", None);
                None
            }
        })
        .collect();
    if descriptions.is_empty() {
        None
    } else {
        problems.text("description", Some(&descriptions.join("\n\n")))
    }
}
fn array<'a, T>(value: Option<&'a Field<Vec<T>>>, field: &str, problems: &mut Problems) -> &'a [T] {
    match value {
        Some(Field::Value(values)) => values,
        Some(Field::Invalid(_)) => {
            problems.required::<()>(field, None);
            &[]
        }
        None => &[],
    }
}
fn ids(
    values: &[Field<String>],
    field: &str,
    problems: &mut Problems,
    parse: impl Fn(&str) -> Result<Curie, Error>,
) -> Option<Box<[Curie]>> {
    if values.is_empty() {
        return None;
    }
    Some(
        values
            .iter()
            .filter_map(|v| {
                let id = match v {
                    Field::Value(v) => parse(v),
                    Field::Invalid(_) => Err(Error::CurieInvalid),
                };
                problems.optional(field, Some(id))
            })
            .collect(),
    )
}
pub(super) fn iri_id(value: &str) -> Result<Curie, Error> {
    if let Some(native) = value
        .strip_prefix("http://purl.obolibrary.org/obo/")
        .or_else(|| value.strip_prefix("https://purl.obolibrary.org/obo/"))
    {
        short_form_id(native)
    } else {
        value.parse()
    }
}

pub(super) fn short_form_id(value: &str) -> Result<Curie, Error> {
    let (prefix, local) = value.split_once('_').ok_or(Error::CurieInvalid)?;
    format!("{prefix}:{local}").parse()
}

fetch! {
fn synonyms(term: &raw::Term, attribution: &Attribution) -> Mapped<Vec<DiseaseSynonym>> {
    let mut problems = Problems {
        source: Source::Ols,
        record: record_text(&term.obo_id),
        list: Vec::new(),
    };
    let mut native_scopes = Vec::new();
    for native in array(term.obo_synonym.as_ref(), "obo_synonym", &mut problems) {
        let Field::Value(native) = native else {
            problems.required::<()>("obo_synonym", None);
            continue;
        };
        let name = problems.required(
            "synonym.name",
            match &native.name {
                Field::Value(name) => Some(name),
                Field::Invalid(_) => None,
            },
        );
        let scope = problems.optional(
            "synonym.scope",
            native.scope.as_ref().map(|s| match s {
                Field::Value(s) => format!("oboInOwl:{}", s.as_str())
                    .parse::<Curie>()
                    .map_err(|_| ()),
                Field::Invalid(_) => Err(()),
            }),
        );
        if let Some(name) = name {
            native_scopes.push((name, scope));
        }
    }
    let mut value = Vec::new();
    for name in array(term.synonyms.as_ref(), "synonyms", &mut problems) {
        let name = problems.required(
            "synonyms",
            match name {
                Field::Value(name) => Some(name),
                Field::Invalid(_) => None,
            },
        );
        if let Some(name) = name {
            value.push({
                let mut record = DiseaseSynonym::new(name.clone().into(), attribution.clone());
                record.scope = native_scopes
                    .iter()
                    .find(|(n, _)| *n == name)
                    .and_then(|(_, s)| s.clone());
                record
            });
        }
    }
    Mapped {
        refusals: crate::Refusal::None,
        value,
        problems: problems.list,
    }
}
}

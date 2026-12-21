//! Map native source metadata with field-local disclosure.
use super::raw::{Hit, Indication, Mechanism, Rows};
use crate::{
    Mapped,
    mapped::{Problems, field_text},
    raw::Field,
};
use biodata::{
    Attribution, DrugDiseaseReference, DrugIdentity, DrugIndicationClaim, DrugNativeTarget,
    DrugStage, DrugTargetRelation, Error, SourceGeneRef,
};
use biomcp_types::{DrugHeader, DrugSource, Source};

fn problems(id: &str) -> Problems {
    Problems {
        source: Source::Opentargets,
        record: crate::mapped::record(id),
        list: Vec::new(),
    }
}
fn native_header(
    id: &str,
    name: Option<Field<String>>,
    p: &mut Problems,
) -> Result<DrugHeader, Error> {
    Ok(DrugHeader {
        name_resolution: None,
        matched_name: None,
        matched_sentence: None,
        currency_notice: None,
        name_status: None,
        application_type_status: None,
        identity: {
            let mut converted = biodata::DrugIdentity::new(
                id.parse()?,
                DrugSource::Opentargets.source().text(),
                biodata::DrugIdentityLevel::Unknown,
            );
            converted.name = field_text(&mut p.list, p.source, p.record.clone(), "name", name);

            converted.r#type = Some("drug".parse()?);
            converted.url = Some(format!("https://platform.opentargets.org/drug/{id}").parse()?);
            converted
        },
    })
}
/// Preserve the source drug identity independently of its optional name.
pub fn header(row: &Drug) -> Result<Mapped<DrugHeader>, Error> {
    let row = &row.0;
    let mut p = problems(&row.id);
    let name = row.name.as_ref().map(|f| match f.as_ref() {
        Some(s) => Field::Value(s.clone()),
        None => Field::Invalid(serde::de::IgnoredAny),
    });
    let value = native_header(&row.id, name, &mut p)?;
    Ok(Mapped {
        refusals: crate::Refusal::None,
        value,
        problems: p.list,
    })
}
/// Refuse malformed candidate identities while preserving their native page total.
pub fn search_headers(raw: Search, skip: usize) -> Mapped<biomcp_types::DrugPage> {
    let raw = raw.0;
    let mut p = problems("");
    let mut items = Vec::new();
    let mut refusals = crate::Refusal::None;
    for row in raw.hits.into_iter().skip(skip) {
        p.record = None;
        let Some(Hit { id, name, entity }) = p.required_field("identity", Some(row)) else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        p.record = crate::mapped::record(&id);
        if entity != "drug" || !id.starts_with("CHEMBL") {
            p.required::<()>("identity", None);
            refusals = crate::Refusal::Refused;
            continue;
        }
        match native_header(&id, name, &mut p) {
            Ok(row) => items.push(row),
            Err(_) => {
                refusals = crate::Refusal::Refused;
                p.required::<()>("identity", None);
            }
        }
    }
    Mapped {
        refusals,
        value: biomcp_types::DrugPage {
            items: items.into(),
            total: Some(raw.total),
            application_type_matched: None,
            application_type_not_stated: None,
        },
        problems: p.list,
    }
}
/// Preserve each target position while admitting independent optional metadata.
pub fn targets(
    drug: &DrugIdentity,
    rows: Mechanisms,
) -> Result<Mapped<Box<[Option<DrugTargetRelation>]>>, Error> {
    let mut p = problems(&drug.id.to_string());
    let mut values = Vec::new();
    let mut refusals = crate::Refusal::None;
    for row in rows.0.into_iter().flat_map(|collection| collection.rows) {
        let Some(row) = p.member("mechanismsOfAction", row.value().ok_or(()), &mut refusals) else {
            values.push(None);
            continue;
        };
        let mechanism = field_text(
            &mut p.list,
            p.source,
            p.record.clone(),
            "mechanismOfAction",
            row.mechanism_of_action,
        );
        // Existing source mapping policy uses a generic relation only when actionType is absent.
        let relation = match row.action_type {
            None => Some("mechanism".parse()?),
            value => field_text(&mut p.list, p.source, p.record.clone(), "actionType", value),
        };
        let Some(targets) = row.targets else { continue };
        let Some(targets) = p.member("targets", targets.value().ok_or(()), &mut refusals) else {
            values.push(None);
            continue;
        };
        for target in targets {
            let Some(target) = p.member("targets", target.value().ok_or(()), &mut refusals) else {
                values.push(None);
                continue;
            };
            let Some(id) = p.member(
                "targets.id",
                target.id.parse::<biodata::EnsemblGeneId>(),
                &mut refusals,
            ) else {
                values.push(None);
                continue;
            };
            let label = field_text(
                &mut p.list,
                p.source,
                p.record.clone(),
                "targets.approvedName",
                target.approved_name,
            );
            let symbol = crate::mapped::field_code_text(
                &mut p.list,
                p.source,
                p.record.clone(),
                "targets.approvedSymbol",
                target.approved_symbol,
            );
            let gene = symbol
                .map(|label| SourceGeneRef::new(label, None, None, Some(id.clone())))
                .transpose()?;
            let native = {
                let mut record = DrugNativeTarget::new("opentargets".parse()?, target.id.parse()?);
                record.label = label;
                record
            };
            values.push(Some(DrugTargetRelation::new(
                drug.clone(),
                gene,
                Some(native),
                relation.clone(),
                mechanism.clone(),
                Box::default(),
                attribution(drug)?,
            )?));
        }
    }
    Ok(Mapped {
        refusals,
        value: values.into(),
        problems: p.list,
    })
}
/// Preserve disease identities independently of optional indication labels and stages.
pub fn indications(
    drug: &DrugIdentity,
    rows: Indications,
) -> Result<Mapped<Box<[DrugIndicationClaim]>>, Error> {
    let mut p = problems(&drug.id.to_string());
    let mut values = Vec::new();
    let mut refusals = crate::Refusal::None;
    for row in rows.0.rows {
        let Some(row) = p.required_field("indications", Some(row)) else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        let Some(id) = p.optional("disease.id", Some(row.disease.id.parse::<biodata::Text>()))
        else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        let label = field_text(
            &mut p.list,
            p.source,
            p.record.clone(),
            "disease.name",
            row.disease.name,
        );
        let stage = p.field("maxClinicalStage", row.max_clinical_stage);
        let disease = {
            let mut record = DrugDiseaseReference::new(
                row.disease
                    .id
                    .split('_')
                    .next()
                    .unwrap_or("opentargets")
                    .parse()?,
                id,
            );
            record.label = label.clone();
            record
        };
        values.push(DrugIndicationClaim::new(
            drug.clone(),
            {
                let mut record = biodata::DrugIndication::default();
                record.indication = label;
                record.disease_references = Box::new([disease]);
                record.stage =
                    stage.map(|value| DrugStage::new("maxClinicalStage".into(), value.into()));

                record
            },
            attribution(drug)?,
        ));
    }
    Ok(Mapped {
        refusals,
        value: values.into(),
        problems: p.list,
    })
}
fn attribution(drug: &DrugIdentity) -> Result<Attribution, Error> {
    Ok({
        let mut record = Attribution::new("opentargets".parse()?);
        record.record = Some(drug.id.to_string().parse()?);
        record
    })
}

/// Accepted source search with private provider fields.
#[derive(Debug)]
pub struct Search(pub(super) super::raw::Search);
impl Search {
    /// Native rows consumed before malformed candidate identities are refused.
    pub fn received(&self) -> usize {
        self.0.hits.len()
    }
}
/// Accepted source drug with private provider fields.
#[derive(Debug)]
pub struct Drug(pub(super) super::raw::Drug);
/// Native mechanism collection retained privately until mapping.
#[derive(Debug, serde::Deserialize)]
#[serde(transparent)]
pub struct Mechanisms(Option<Rows<Mechanism>>);
/// Native indication collection retained privately until mapping.
#[derive(Debug, serde::Deserialize)]
#[serde(transparent)]
pub struct Indications(Rows<Indication>);
impl Drug {
    /// Select the source's original complete mechanism collection.
    pub fn mechanisms(self) -> Mechanisms {
        Mechanisms(self.0.mechanisms_of_action)
    }
    /// Select the source's original complete indication collection.
    pub fn indications(self) -> Indications {
        Indications(self.0.indications)
    }
}

/// Map a drug reply's identity, indications and targets as the drug's sections map them; a
/// mechanism row the source sends malformed is left out, as the targets section leaves it out.
pub(super) fn evidence(row: super::raw::Drug) -> Result<super::Evidence, Error> {
    let drug = Drug(row);
    let identity = header(&drug)?.value.identity;
    let Drug(row) = drug;
    let claims = indications(&identity, Indications(row.indications))?.value;
    let relations = targets(&identity, Mechanisms(row.mechanisms_of_action))?
        .value
        .into_vec()
        .into_iter()
        .flatten()
        .collect();
    Ok((identity, claims, relations))
}

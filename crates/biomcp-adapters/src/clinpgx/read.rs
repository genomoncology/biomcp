//! Native min and base tiers; complete bounded collections stay in the shared cache.
use super::{SPEC, collection_reply::Collection};
use crate::{Mapped, mapped::Problems, pgx_sources::Native as NativeRow, raw::Field};
use biodata::{
    ClinPgxAccession, GeneSymbol, PgxAnnotationDetail, PgxAnnotationHeader, PgxAnnotationReference,
};
use biomcp_fetch::{Arg, BadReply, Freshness, Leg, Reply, RequestError};
use biomcp_fetch::{Input, Read};
use biomcp_types::{PgxAnnotationGet, PgxAnnotationKind, PgxGet, PgxSearch};
use serde::Deserialize;
/// Bounded whole native collection with no claimed server-wide total.
#[derive(Debug, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
struct Native<T> {
    /// Complete native result.
    data: T,
    status: Box<str>,
}
impl<T: serde::de::DeserializeOwned> Reply for Native<T> {
    fn check(&self) -> Result<(), BadReply> {
        if self.status.as_ref() == "success" {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}

fn collection<T: serde::de::DeserializeOwned + NativeRow>(
    leg: &Leg<'_>,
    path: &'static str,
    selector: (&str, &str),
    check: impl Fn(&T::Value) -> Result<(), &'static str>,
) -> Result<Mapped<Vec<T::Value>>, RequestError> {
    let endpoint = SPEC
        .get(path)
        .fresh(Freshness::Days(1))
        .bytes(4 * 1024 * 1024)
        .json_absence();
    let reply: Collection<T> = leg
        .call(
            &endpoint,
            Input::Params(&[
                (selector.0, Arg::Text(selector.1)),
                ("view", Arg::Text("min")),
            ]),
            Read::json(),
        )?
        .value;
    let data = match reply {
        Collection::Success(rows) => rows,
        Collection::Fail(_) => Vec::new(),
    };
    let mut cx = Problems {
        source: biomcp_types::Source::ClinPgx,
        record: None,
        list: Vec::new(),
    };
    let mut value = Vec::new();
    let mut refusals = crate::Refusal::None;
    for row in data {
        cx.record = None;
        if let Some(raw) = cx.field("record", Some(row)) {
            cx.record = raw.record();
            let before = cx.list.len();
            if let Some(row) = raw.map(&mut cx, &mut refusals) {
                match check(&row) {
                    Ok(()) => value.push(row),
                    Err(field) if cx.list.len() == before => {
                        refusals = crate::Refusal::Refused;
                        cx.required::<()>(field, None);
                    }
                    Err(_) => refusals = crate::Refusal::Refused,
                }
            } else {
                refusals = crate::Refusal::Refused;
            }
        } else {
            refusals = crate::Refusal::Refused;
        }
    }
    Ok(Mapped {
        refusals,
        value,
        problems: cx.list,
    })
}
/// Clinical min preserves full locations, evidence labels and relationship arrays.
pub fn clinical(
    leg: &Leg<'_>,
    q: &PgxGet,
    symbol: &GeneSymbol,
) -> Result<Mapped<Vec<PgxAnnotationHeader>>, RequestError> {
    let symbol = symbol.as_str();
    let mut rows = collection::<super::annotation_raw::PgxAnnotationHeader>(
        leg,
        super::CLINICAL_PATH,
        ("location.genes.symbol", symbol),
        |row: &PgxAnnotationHeader| {
            let matched = row.location.as_ref().is_some_and(|location| {
                location
                    .genes
                    .iter()
                    .any(|gene| gene.symbol.as_deref() == Some(symbol))
            });
            if matched {
                Ok(())
            } else {
                Err("location.genes")
            }
        },
    )?;
    rows.value.retain(|row| {
        q.level().is_none_or(|level| {
            row.level_of_evidence
                .as_ref()
                .and_then(|e| e.term.as_deref())
                == Some(level.as_str())
        }) && q.drug().is_none_or(|drug| matches_drug(row, drug.as_str()))
    });
    Ok(rows)
}

/// Clinical annotations selected by an exact rsID, a drug accession or an exact drug name.
///
/// ClinPGx matches drug names case-sensitively, so a caller's name is sent as typed unless
/// another source supplied the drug's ClinPGx accession.
pub fn search(
    leg: &Leg<'_>,
    q: &biomcp_types::ResolvedSearch<PgxSearch>,
    chemical: Option<&ClinPgxAccession>,
) -> Result<Mapped<Vec<PgxAnnotationHeader>>, RequestError> {
    if let Some(variant) = q.variant() {
        let rsid = variant.to_string();
        return collection::<super::annotation_raw::PgxAnnotationHeader>(
            leg,
            super::CLINICAL_PATH,
            ("location.fingerprint", &rsid),
            |row| {
                matches_variant(row, &rsid)
                    .then_some(())
                    .ok_or("location.variant")
            },
        );
    }
    if let Some(chemical) = chemical {
        return collection::<super::annotation_raw::PgxAnnotationHeader>(
            leg,
            super::CLINICAL_PATH,
            ("relatedChemicals.accessionId", chemical.as_str()),
            |row| {
                row.related_chemicals
                    .iter()
                    .any(|related| &related.id == chemical)
                    .then_some(())
                    .ok_or("relatedChemicals")
            },
        );
    }
    let drug = q
        .drug()
        .ok_or(biomcp_fetch::InputError::Serialization)?
        .as_str();
    collection::<super::annotation_raw::PgxAnnotationHeader>(
        leg,
        super::CLINICAL_PATH,
        ("relatedChemicals.name", drug),
        |row| {
            matches_drug(row, drug)
                .then_some(())
                .ok_or("relatedChemicals")
        },
    )
}

fn matches_variant(row: &PgxAnnotationHeader, rsid: &str) -> bool {
    row.location.as_ref().is_some_and(|location| {
        [
            location.rsid.as_deref(),
            location.display_name.as_deref(),
            location
                .variant
                .as_ref()
                .and_then(|variant| variant.symbol.as_deref()),
            location
                .variant
                .as_ref()
                .and_then(|variant| variant.name.as_deref()),
        ]
        .into_iter()
        .flatten()
        .any(|value| value.eq_ignore_ascii_case(rsid))
    })
}

fn matches_drug(row: &PgxAnnotationHeader, drug: &str) -> bool {
    row.related_chemicals.iter().any(|chemical| {
        chemical
            .name
            .as_deref()
            .is_some_and(|name| name.eq_ignore_ascii_case(drug))
    })
}
/// Reference collections remain independent; neither supplies full guidance.
pub fn references(
    leg: &Leg<'_>,
    kind: Option<PgxAnnotationKind>,
    symbol: &GeneSymbol,
) -> Result<Mapped<Vec<PgxAnnotationReference>>, RequestError> {
    let (path, class) = match kind {
        Some(PgxAnnotationKind::Guideline) => ("/data/guidelineAnnotation", "GuidelineAnnotation"),
        Some(PgxAnnotationKind::Label) => ("/data/labelAnnotation", "LabelAnnotation"),
        _ => return Err(biomcp_fetch::InputError::Serialization.into()),
    };
    collection::<super::annotation_raw::PgxAnnotationReference>(
        leg,
        path,
        ("relatedGenes.symbol", symbol.as_str()),
        |row| {
            if row.obj_cls.as_ref() == class {
                Ok(())
            } else {
                Err("objCls")
            }
        },
    )
}
/// Check exact returned accession on every read before cache admission.
pub fn annotation(
    leg: &Leg<'_>,
    q: &PgxAnnotationGet,
) -> Result<Mapped<Option<PgxAnnotationDetail>>, RequestError> {
    let endpoint = SPEC
        .get(super::CLINICAL_PATH)
        .with_path(format!("/data/clinicalAnnotation/{}", q.id()))?
        .fresh(Freshness::Days(1))
        .bytes(4 * 1024 * 1024);
    let body: Native<Field<super::detail_raw::PgxAnnotationDetail>> = leg
        .call(
            &endpoint,
            Input::Params(&[("view", Arg::Text("base"))]),
            Read::json().check(&|_| Ok(())).cache_if(&|_| true),
        )?
        .value;
    let mut cx = Problems {
        source: biomcp_types::Source::ClinPgx,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let record = match cx.field("record", Some(body.data)) {
        Some(row) => Some(row),
        None => {
            refusals = crate::Refusal::Refused;
            None
        }
    };
    let value = record.and_then(|raw| {
        cx.record = raw.record();
        let Some(row) = raw.map(&mut cx, &mut refusals) else {
            refusals = crate::Refusal::Refused;
            return None;
        };
        if row.accession_id == *q.id() {
            Some(row)
        } else {
            refusals = crate::Refusal::Refused;
            cx.required("record", None)
        }
    });
    Ok(Mapped {
        refusals,
        value,
        problems: cx.list,
    })
}

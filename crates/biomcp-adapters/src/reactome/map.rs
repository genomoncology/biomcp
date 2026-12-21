use super::raw;
use crate::mapped::Problems;
use biodata::{Pathway, PathwayId, ReactomeId};
use biomcp_decode::BadReply;
use biomcp_types::{Source, pathway_header};

pub(super) fn fields(record: &str) -> Problems {
    Problems {
        source: Source::Reactome,
        record: crate::mapped::record(record),
        list: Vec::new(),
    }
}
pub(super) fn identity(id: &str, species: &str, class: &str) -> Result<ReactomeId, BadReply> {
    if !human_pathway(species, class) {
        return Err(BadReply);
    }
    id.parse().map_err(|_| BadReply)
}
pub(super) fn human_pathway(species: &str, class: &str) -> bool {
    species == "Homo sapiens" && matches!(class, "Pathway" | "TopLevelPathway" | "CellLineagePath")
}
pub(super) fn hit(row: &raw::Hit, problems: &mut Problems) -> Option<Pathway> {
    if row.species.len() != 1 {
        return None;
    }
    let id = problems.optional(
        "identity",
        Some(identity(&row.st_id, row.species.first()?, &row.exact_type)),
    )?;
    // Reactome inserts only these highlight spans into the native display name.
    let name = problems.optional(
        "name",
        row.name.as_ref().map(|field| {
            let value = field.as_ref().ok_or(BadReply)?;
            crate::mapped::source_text(
                &value
                    .replace("<span class=\"highlighting\" >", "")
                    .replace("</span>", ""),
            )
        }),
    );
    Some(pathway_header(PathwayId::Reactome(id), name, None, None))
}
fetch! {
use crate::raw::Field;
use biodata::{PathwayLiteratureRef, PathwaySummation, Text};
use biomcp_types::{PathwayCard, PathwaySection};
pub(super) fn native_text(value: Option<&Field<String>>) -> Option<&str> {
    match value {
        Some(Field::Value(value)) => Some(value),
        _ => None,
    }
}
pub(super) fn metadata(
    problems: &mut Problems,
    field: &str,
    value: Option<&Field<String>>,
    required: bool,
) -> Option<Text> {
    if value.is_none() && !required {
        return None;
    }
    let admit = if matches!(
        field,
        "name" | "pathways.name" | "references.title" | "summations.text"
    ) {
        crate::mapped::source_text
    } else {
        crate::mapped::text
    };
    let value = problems.optional(field, native_text(value).map(admit));
    problems.required(field, value)
}
pub(super) fn header(row: &raw::Card, problems: &mut Problems) -> Option<Pathway> {
    let id = problems.optional(
        "identity",
        Some(identity(&row.st_id, &row.species_name, &row.schema_class)),
    )?;
    let name = metadata(problems, "name", row.display_name.as_ref(), false);
    let prefix = format!("{}.", row.st_id);
    let version = native_text(row.st_id_version.as_ref()).filter(|v| {
        v.strip_prefix(&prefix)
            .is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
    });
    let version = problems.required("version", version.and_then(|v| crate::mapped::text(v).ok()));
    Some(pathway_header(PathwayId::Reactome(id), name, version, None))
}
pub(super) fn card(row: raw::Card, summary: bool, problems: &mut Problems) -> Option<PathwayCard> {
    let head = header(&row, problems)?;
    let summations = if summary {
        problems
            .optional("summations", row.summation.map(|v| v.value().ok_or(())))
            .map(|rows| {
                rows.into_iter()
                    .filter_map(|row| {
                        let row = problems.required("summations.identity", row.value())?;
                        let text = problems
                            .field("summations.text", row.text)
                            .and_then(|value| {
                                problems.required(
                                    "summations.text",
                                    (!value.trim().is_empty()).then(|| value.into()),
                                )
                            });
                        Some({
                            let mut record = PathwaySummation::new(problems.optional(
                                "summations.identity",
                                Some(crate::mapped::identifier("Reactome", row.db_id)),
                            )?);
                            record.text = text;
                            record
                        })
                    })
                    .collect()
            })
    } else {
        None
    };
    let references = if summary {
        problems
            .optional(
                "references",
                row.literature_reference.map(|v| v.value().ok_or(())),
            )
            .map(|rows| {
                rows.into_iter()
                    .filter_map(|row| {
                        let row = problems.required("references.identity", row.value())?;
                        literature(row, problems)
                    })
                    .collect()
            })
    } else {
        None
    };
    Some(PathwayCard {
        pathway: {
            let mut record = head;
            record.summations = summations;
            record.references = references;
            record
        },
        release: None,
        description_truncated: None,
        sections: vec![
            PathwaySection::Summary,
            PathwaySection::Genes,
            PathwaySection::Events,
        ]
        .into(),
        genes: None,
        events: None,
    })
}
fn literature(row: raw::Literature, problems: &mut Problems) -> Option<PathwayLiteratureRef> {
    Some({
        let mut record = PathwayLiteratureRef::new(problems.optional(
            "references.identity",
            Some(crate::mapped::identifier("Reactome", row.db_id)),
        )?);
        record.pubmed = problems.optional(
            "references.pubmed",
            row.pub_med_identifier
                .map(|v| v.value().and_then(|v| biodata::Pmid::new(v).ok()).ok_or(())),
        );
        record.title = metadata(problems, "references.title", row.title.as_ref(), false);
        record.url = metadata(problems, "references.url", row.url.as_ref(), false);
        record
    })
}
}

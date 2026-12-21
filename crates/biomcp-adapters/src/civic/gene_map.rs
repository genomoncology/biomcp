//! CIViC's gene entry as BioData, checked against the gene BioMCP asked for.
use super::raw;
use crate::raw::Field;
use biodata::{NcbiGeneId, Text};
use biomcp_types::{CivicGene, Section, Source, SourceRecord};

/// Map one gene alias, or `None` when CIViC's entry is refused: no valid identifier, or an
/// Entrez identity other than the one requested.
pub(super) fn map(
    gene: &raw::Gene,
    requested: NcbiGeneId,
    cx: &mut crate::mapped::Problems,
) -> Option<Section<CivicGene>> {
    let id = gene
        .id
        .as_ref()
        .and_then(Field::as_ref)
        .copied()
        .filter(|id| *id > 0 && *id <= i32::MAX as u64);
    cx.record = id.and_then(crate::mapped::record);
    let id = cx.required("id", id)?;
    let entrez = cx.optional(
        "entrezId",
        gene.entrez_id.as_ref().map(|value| {
            value
                .as_ref()
                .copied()
                .ok_or(())
                .and_then(|id| NcbiGeneId::new(id).map_err(|_| ()))
        }),
    );
    let entrez = cx.required("entrezId", entrez)?;
    if entrez != requested {
        cx.required::<()>("entrezId", None);
        return None;
    }
    let url = cx.optional(
        "link",
        gene.link.as_ref().map(|field| {
            field.as_ref().ok_or(()).and_then(|link| {
                if !link.starts_with("/features/") {
                    return Err(());
                }
                Text::new(&format!("https://civicdb.org{link}")).map_err(|_| ())
            })
        }),
    );
    let description = cx.optional(
        "description",
        gene.description.as_ref().map(|field| {
            field
                .as_ref()
                .ok_or(())
                .and_then(|text| crate::native_text::admit(text).map_err(|_| ()))
        }),
    );
    let variants = cx.optional(
        "variants",
        gene.variants.as_ref().map(|field| field.as_ref().ok_or(())),
    );
    let variant_count = variants.and_then(|variants| {
        cx.optional(
            "variants.totalCount",
            variants
                .total_count
                .as_ref()
                .map(|field| field.as_ref().copied().ok_or(())),
        )
    });
    Some(if variant_count == Some(0) && description.is_none() {
        Section::Empty {
            source: Source::Civic,
            record: Some(SourceRecord::unstated(cx.record.clone()?, url)),
        }
    } else {
        Section::Data {
            source: Source::Civic,
            data: {
                let mut record = CivicGene::new(
                    cx.optional("id", Some(crate::mapped::identifier("CIViC", id)))?,
                );
                record.variant_count = variant_count;
                record.url = url;
                record.description = description;
                record
            },
        }
    })
}

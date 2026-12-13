use super::raw::{Object, Relation, VersionRow, XmlLab, XmlTest};
use super::version::{test_header, version};
use biodata::{
    GtrConditionReference, GtrConditionRelation, GtrGeneReference, GtrGeneRelation, GtrMethod,
    GtrMethodList, GtrTestRelation, GtrTestVersion, Text,
};
use biomcp_fetch::RequestError;
use biomcp_types::{DiagnosticSection, GtrCard, GtrHeader};
pub(super) enum Link {
    Listing,
    ExactVersion,
}

/// GTR's record page for the version, or for its listing.
fn url(v: &VersionRow, link: Link) -> Result<Text, RequestError> {
    let bad = || biomcp_fetch::bad_reply(biomcp_types::Source::Gtr, None);
    let (base, version) = v
        .test_accession_ver
        .as_str()
        .strip_prefix("GTR")
        .and_then(|id| id.split_once('.'))
        .ok_or_else(bad)?;
    let base: u32 = base.parse().map_err(|_| bad())?;
    Text::new(&format!(
        "https://www.ncbi.nlm.nih.gov/gtr/tests/{}",
        match link {
            Link::Listing => format!("classic/{base}/"),
            Link::ExactVersion => format!("{base}.{version}/"),
        }
    ))
    .map_err(|_| bad())
}

pub(super) fn header(
    v: &VersionRow,
    xml: Option<&XmlTest>,
    problems: &mut Vec<biomcp_types::Problem>,
    link: Link,
) -> Result<GtrHeader, RequestError> {
    let url = url(v, link)?;
    Ok(GtrHeader {
        test: test_header(v, xml, problems),
        gene_count: gene_count(&v.genes),
        url,
    })
}
/// Distinct symbols in the pipe-separated native genes cell; absent when the cell is empty.
fn gene_count(cell: &str) -> Option<u64> {
    let genes: std::collections::HashSet<_> = cell.split('|').filter(|g| !g.is_empty()).collect();
    (!genes.is_empty()).then_some(genes.len() as u64)
}
pub(super) fn card(
    v: &VersionRow,
    xml: Option<&XmlTest>,
    lab: Option<&XmlLab>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Result<GtrCard, RequestError> {
    let url = url(v, Link::ExactVersion)?;
    let GtrTestVersion {
        header: test,
        details,
        ..
    } = version(v, xml, lab, problems);
    let xml_release_url = if test.specimens.is_empty()
        && details.laboratory_certifications.is_empty()
        && details.laboratory_address.is_none()
        && details.laboratory_directors.is_empty()
        && details.order_url.is_none()
        && details.test_url.is_none()
    {
        None
    } else {
        Some(
            Text::new(&format!("{}{}", super::SPEC.base, super::bundle::XML_PATH))
                .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::Gtr, None))?,
        )
    };
    Ok(GtrCard {
        header: GtrHeader {
            test,
            gene_count: gene_count(&v.genes),
            url,
        },
        details,
        xml_release_url,
        sections: vec![
            DiagnosticSection::Genes,
            DiagnosticSection::Conditions,
            DiagnosticSection::Methods,
        ]
        .into(),
    })
}
pub(super) fn relation(
    r: &Relation,
    cx: &mut crate::mapped::Problems,
    refusals: &mut crate::Refusal,
) -> Option<GtrTestRelation> {
    cx.record = crate::mapped::record(&r.id);
    let (test_type, unlisted_test_type) = super::raw::test_type(
        cx.optional(
            "test_type",
            r.test_type
                .as_ref()
                .map(|value| value.as_ref().map(|v| &**v).ok_or(())),
        ),
    );
    let medgen = cx.optional(
        "GTR_identifier",
        (!r.medgen.is_empty()).then(|| format!("MedGen:{}", r.medgen).parse()),
    );
    if r.object == Object::Gene {
        // A non-GeneID cell such as native -1 remains literal context, not a converted identifier.
        let gene_id = r.object_id.parse::<biodata::NcbiGeneId>().ok();
        let label = cx.checked_text(
            "gene_symbol",
            (!r.gene_symbol.is_empty()).then_some(&r.gene_symbol),
        );
        if gene_id.is_none() && label.is_none() {
            *refusals = crate::Refusal::Refused;
            cx.required::<()>("gene_symbol", None);
            return None;
        }
        Some(GtrTestRelation::Gene({
            let mut record = GtrGeneRelation::new(
                r.id.clone(),
                {
                    let mut record = GtrGeneReference::default();
                    record.label = label;
                    record.ncbi_gene_id = gene_id;
                    record
                },
                r.mim.clone(),
                r.object_name.clone(),
            );
            record.test_type = test_type;
            record.unlisted_test_type = unlisted_test_type;
            record.native_gene_or_snomed_ct_id =
                (!r.object_id.is_empty() && gene_id.is_none()).then(|| r.object_id.clone());
            record.native_medgen = medgen;
            record
        }))
    } else {
        let Some(id) = cx.required("GTR_identifier", medgen) else {
            *refusals = crate::Refusal::Refused;
            return None;
        };
        let label = cx.text(
            "object_name",
            (!r.object_name.is_empty()).then_some(&r.object_name),
        );
        Some(GtrTestRelation::Condition({
            let mut record = GtrConditionRelation::new(
                r.id.clone(),
                {
                    let mut record = GtrConditionReference::new(id);
                    record.label = label;
                    record
                },
                r.mim.clone(),
                r.object_id.clone(),
            );
            record.test_type = test_type;
            record.unlisted_test_type = unlisted_test_type;
            record
        }))
    }
}
pub(super) fn methods(v: &VersionRow) -> Vec<GtrMethod> {
    [
        (GtrMethodList::Categories, &v.method_categories),
        (GtrMethodList::Methods, &v.methods),
        (GtrMethodList::Platforms, &v.platforms),
    ]
    .into_iter()
    .flat_map(|(list, cell)| {
        cell.split('|')
            .enumerate()
            .filter(|(_, value)| !value.is_empty())
            .map(move |(index, value)| {
                GtrMethod::new(
                    v.test_accession_ver.clone(),
                    list,
                    index as u32,
                    value.into(),
                )
            })
    })
    .collect()
}

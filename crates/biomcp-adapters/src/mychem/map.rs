use super::kinds;
use super::kinds::name;
use super::links::{native_xrefs, strings};
#[cfg(feature = "fetch")]
use super::raw::Page;
use super::raw::{Component, Hit};
pub(super) use crate::mapped::text;
use biodata::{DrugIdentityLevel, DrugIdentityRelation};
use biomcp_decode::BadReply;
#[cfg(feature = "fetch")]
use biomcp_fetch::Leg;
#[cfg(feature = "fetch")]
use biomcp_types::DrugPage;
use biomcp_types::{DrugCard, DrugHeader, DrugSource};
/// The record's components that `admitted` lets through, in the source's order.
pub(super) fn components(
    hit: Hit,
    admitted: &dyn Fn(&str) -> bool,
    problems: &mut crate::mapped::Problems,
) -> (String, Option<u64>, Vec<(&'static str, Component)>) {
    let mut rows = Vec::new();
    for (name, values) in [
        ("drugbank", hit.drugbank),
        ("chembl", hit.chembl),
        ("drugcentral", hit.drugcentral),
        ("gtopdb", hit.gtopdb),
        ("unii", hit.unii),
        ("ndc", hit.ndc),
        ("openfda", hit.openfda),
    ] {
        if admitted(name)
            && let Some(value) = values.and_then(|value| problems.required(name, value.value()))
        {
            for row in value.values() {
                if let Some(row) = problems.required(name, row.value()) {
                    rows.push((name, super::normalize::component(row, name, problems)));
                }
            }
        }
    }
    (hit.id, problems.field("_version", hit.version), rows)
}
fn header(id: &str, rows: &[(&str, Component)]) -> Result<DrugHeader, BadReply> {
    Ok(DrugHeader {
        name_resolution: None,
        matched_name: None,
        matched_sentence: None,
        currency_notice: None,
        name_status: None,
        application_type_status: None,
        identity: {
            let mut record = biodata::DrugIdentity::new(
                id.parse().map_err(|_| BadReply)?,
                DrugSource::Mychem.source().text(),
                DrugIdentityLevel::Unknown,
            );

            record.name = rows
                .iter()
                .find_map(|(_, c)| name(c))
                .map(crate::mapped::source_text)
                .transpose()?;
            record.r#type = rows
                .iter()
                .find_map(|(_, c)| {
                    c.molecule_type
                        .as_deref()
                        .or(c.r#type.as_deref())
                        .or(c.ingredient_type.as_deref())
                        .or(c.producttypename.as_deref())
                })
                .map(text)
                .transpose()?;
            record.url = Some(text(&super::by_key::url(id))?);
            record
        },
    })
}
#[cfg(feature = "fetch")]
/// One page, with the native evidence for each mapped item: its speaking rows, and every product
/// row's brand and ingredient names, including combination rows the speaking rows leave out.
pub(super) fn page(
    page: Page,
    leg: &Leg<'_>,
    query: &str,
    matching: super::names::NameMatch,
    mut observe: impl FnMut(
        &DrugHeader,
        &[(&str, Component)],
        &[(String, String)],
        Option<f64>,
        &mut crate::mapped::Problems,
    ),
) -> Result<crate::Mapped<DrugPage>, BadReply> {
    let mut problems = crate::mapped::Problems {
        source: biomcp_types::Source::Mychem,
        record: None,
        list: Vec::new(),
    };
    let mut items = Vec::new();
    let mut refusals = crate::Refusal::None;
    for hit in page.hits {
        problems.record = None;
        let Some(hit) = problems.field("_id", Some(hit)) else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        problems.record = crate::mapped::record(&hit.id);
        if problems.optional("_id", Some(hit.identity())).is_none() {
            refusals = crate::Refusal::Refused;
            continue;
        }
        let score = hit.score();
        let (id, _, rows) = components(
            hit,
            &crate::drug_sources::components::on_leg(leg),
            &mut problems,
        );
        let products = super::name_hits::product_labels(&rows);
        let rows = super::names::speaking(rows);
        let mut item = header(&id, &rows)?;
        item.matched_name = matching(&rows, query);
        observe(&item, &rows, &products, score, &mut problems);
        items.push(item);
    }
    Ok(crate::Mapped {
        refusals,
        value: DrugPage {
            items: items.into(),
            total: Some(page.total),
            application_type_matched: None,
            application_type_not_stated: None,
        },
        problems: problems.list,
    })
}
pub(super) fn card(
    hit: Hit,
    admitted: &dyn Fn(&str) -> bool,
) -> Result<crate::Mapped<super::record::Card>, BadReply> {
    let mut mapped = crate::mapped::Problems {
        source: biomcp_types::Source::Mychem,
        record: crate::mapped::record(&hit.id),
        list: Vec::new(),
    };
    let (id, version, rows) = components(hit, admitted, &mut mapped);
    let mut card = DrugCard {
        header: header(&id, &rows)?,
        cross_references: Box::default(),
        parents: Box::default(),
        products: Box::default(),
        formulations: Box::default(),
        retrieved: None,
        available_sections: Box::default(),
        next: Box::default(),
        content_revision: None,
        details: {
            let mut record = biodata::DrugRecordDetails::default();

            record.version = version.map(|n| text(&n.to_string())).transpose()?;
            record
        },
    };
    let mut problems = mapped.list;
    let (mut aliases, mut official, mut brands, mut codes) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut refs = Vec::new();
    let mut parents = Vec::new();
    for (component, c) in rows {
        aliases.extend(aliases_for(&c));
        official.extend(kinds::official(&c));
        brands.extend(kinds::brands(&c));
        codes.extend(kinds::typed(&c, crate::drug_card::code_name));
        refs.extend(references_for(&id, component, &c, &mut problems));
        refs.extend(native_xrefs(&id, component, &c, &mut problems));
        parents.extend(parents_for(&id, component, &c, &mut problems));
    }
    card.alternate_names = kinds::distinct(aliases)?;
    card.official_names = kinds::distinct(official)?;
    card.brand_names = kinds::distinct(brands)?;
    card.code_names = kinds::distinct(codes)?;
    let references = super::record::distinct(refs);
    let parents = super::record::distinct(parents);
    if !references.is_empty() || !parents.is_empty() || !problems.is_empty() {
        card.available_sections = vec![biomcp_types::DrugSection::Xrefs].into();
    }
    Ok(crate::Mapped {
        refusals: crate::Refusal::None,
        value: super::record::Card {
            card,
            references,
            parents,
        },
        problems,
    })
}

pub(super) fn aliases_for(c: &Component) -> Vec<String> {
    let mut aliases = super::kinds::synonyms(c).collect::<Vec<_>>();
    for values in [&c.generic_name, &c.brand_name] {
        aliases.extend(
            values
                .as_ref()
                .map(strings)
                .unwrap_or_default()
                .into_iter()
                .flat_map(super::kinds::split)
                .map(str::to_owned),
        );
    }
    aliases
}
fn references_for(
    id: &str,
    component: &str,
    c: &Component,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Vec<DrugIdentityRelation> {
    let mut refs = Vec::new();
    for (relation, target) in [
        (
            "drugbank.id",
            c.id.as_deref().filter(|_| component == "drugbank"),
        ),
        ("chembl.molecule_chembl_id", c.molecule_chembl_id.as_deref()),
        (
            "drugcentral.id",
            c.id.as_deref().filter(|_| component == "drugcentral"),
        ),
        ("gtopdb.ligand_id", c.ligand_id.as_deref()),
        ("gtopdb.chembl_id", c.chembl_id.as_deref()),
        ("unii.unii", c.unii.as_deref()),
        ("unii.rxcui", c.rxcui.as_deref()),
        ("unii.ncit", c.ncit.as_deref()),
        ("ndc.product_id", c.product_id.as_deref()),
        ("ndc.productndc", c.productndc.as_deref()),
        ("ndc.applicationnumber", c.applicationnumber.as_deref()),
    ] {
        if let Some(target) = target {
            let native_name = match relation {
                "drugbank.id"
                | "chembl.molecule_chembl_id"
                | "gtopdb.ligand_id"
                | "unii.unii"
                | "ndc.product_id"
                | "ndc.productndc" => name(c),
                _ => None,
            };
            refs.extend(super::links::mapped_reference(
                id,
                component,
                c,
                relation,
                target,
                native_name,
                problems,
            ));
        }
    }
    for (relation, values) in [
        ("openfda.spl_set_id", &c.spl_set_id),
        ("openfda.application_number", &c.application_number),
        ("chembl.atc_classifications", &c.atc_classifications),
    ] {
        for target in values.as_ref().map(strings).unwrap_or_default() {
            refs.extend(super::links::mapped_reference(
                id, component, c, relation, target, None, problems,
            ));
        }
    }
    refs
}
fn parents_for(
    id: &str,
    component: &str,
    c: &Component,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Vec<DrugIdentityRelation> {
    let mut parents = Vec::new();
    if let Some(h) = &c.molecule_hierarchy {
        for (relation, target) in [
            (
                "chembl.molecule_hierarchy.parent_chembl_id",
                &h.parent_chembl_id,
            ),
            (
                "chembl.molecule_hierarchy.active_chembl_id",
                &h.active_chembl_id,
            ),
        ] {
            if let Some(target) = target {
                parents.extend(super::links::mapped_reference(
                    id, component, c, relation, target, None, problems,
                ));
            }
        }
    }
    parents
}

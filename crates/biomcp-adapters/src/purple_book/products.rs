//! Group matching FDA presentations by application without losing their distinctions.
use super::{dates::Dates, stored::is_unlinked};
use biomcp_types::{
    DrugPurpleBookProducts, PurpleBookDesignationCount, PurpleBookLicense, PurpleBookPresentation,
    PurpleBookProduct, PurpleBookReference,
};
use std::collections::{BTreeMap, BTreeSet};

/// Summarize matching FDA presentations in BLA order with shared reference evidence.
pub fn summarize(
    release_month: biodata::SourceReleaseDate,
    rows: &[PurpleBookPresentation],
) -> DrugPurpleBookProducts {
    let references = references(rows);
    // One reference is shared only when FDA names it for every biosimilar listed.
    let per_product =
        references.len() > 1 || (!references.is_empty() && rows.iter().any(is_unlinked));
    let items: Box<[_]> = rows
        .chunk_by(|left, right| left.bla == right.bla)
        .filter_map(|rows| product(rows, per_product))
        .collect();
    DrugPurpleBookProducts {
        release_month,
        total: items.len() as u64,
        references,
        items,
    }
}

fn product(rows: &[PurpleBookPresentation], per_product: bool) -> Option<PurpleBookProduct> {
    let first = rows.first()?;
    let approval = Dates::read(rows.iter().map(|row| row.approval_date.as_deref()));
    let interchangeability = Dates::read(
        rows.iter()
            .map(|row| row.interchangeability_date.as_deref()),
    );
    let expiration = Dates::read(
        rows.iter()
            .map(|row| row.first_interchangeable_exclusivity_expiration.as_deref()),
    );
    let mut counts = BTreeMap::new();
    for row in rows {
        *counts
            .entry((row.license_type, row.unlisted_license_type.clone()))
            .or_insert(0) += 1;
    }
    let applicant = rows.iter().find_map(|row| row.applicant.as_deref());
    Some({
        let mut record = PurpleBookProduct::new(
            first.bla.clone(),
            first.name.clone(),
            first.proper_name.clone(),
            rows.len() as u32,
            counts
                .into_iter()
                .map(|((license_type, unlisted_license_type), count)| {
                    let mut record = PurpleBookDesignationCount::new(count);
                    record.license_type = license_type;
                    record.unlisted_license_type = unlisted_license_type;
                    record
                })
                .collect(),
        );
        record.other_names = other(rows.iter().map(|row| row.name.as_ref()), Some(&first.name));
        record.other_proper_names = other(
            rows.iter().map(|row| row.proper_name.as_ref()),
            Some(&first.proper_name),
        );
        record.applicant = applicant.map(Into::into);
        record.other_applicants = other(
            rows.iter().filter_map(|row| row.applicant.as_deref()),
            applicant,
        );
        record.references = if per_product {
            references(rows)
        } else {
            Box::default()
        };
        record.earliest_approval_date = approval.earliest.clone();
        record.approval_date_unreported = approval.unreported;
        record.approval_dates = approval.differing();
        record.earliest_interchangeability_date = interchangeability.earliest.clone();
        record.interchangeability_date_unreported = interchangeability.unreported;
        record.interchangeability_dates = interchangeability.differing();
        record.first_interchangeable_exclusivity_expirations = expiration.values;
        record.first_interchangeable_exclusivity_expiration_unreported = expiration.unreported;
        record
    })
}

fn other<'a>(values: impl Iterator<Item = &'a str>, first: Option<&str>) -> Box<[Box<str>]> {
    values
        .filter(|value| Some(*value) != first)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(Into::into)
        .collect()
}

fn references(rows: &[PurpleBookPresentation]) -> Box<[PurpleBookReference]> {
    let mut by_names = BTreeMap::new();
    for row in rows
        .iter()
        .filter(|row| row.license_type != Some(PurpleBookLicense::Standalone))
        // A row of an unlisted licence type names a reference product only when FDA prints one.
        .filter(|row| !row.reference_name.is_empty() || !row.reference_proper_name.is_empty())
    {
        by_names
            .entry((&row.reference_name, &row.reference_proper_name))
            .or_insert(row);
    }
    by_names
        .into_values()
        .map(|row| {
            let mut record = PurpleBookReference::new(
                row.reference_name.clone(),
                row.reference_proper_name.clone(),
            );
            record.bla = row.reference_bla.clone();
            record.bla_candidates = row.reference_bla_candidates.clone();
            record
        })
        .collect()
}

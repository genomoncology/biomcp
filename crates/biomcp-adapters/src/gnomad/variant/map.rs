//! Map nullable measurements without changing source allele or cohort identity.
use super::{CohortFrequency, Derivation, Group, Subset, Va, Variant, raw};
use crate::{Mapped, Refusal, mapped::Problems, raw::Field};
use biomcp_types::Source;

pub(super) fn variant(value: Option<Field<raw::Variant>>, id: &str) -> Mapped<Option<Variant>> {
    let mut problems = Problems {
        source: Source::Gnomad,
        record: crate::mapped::record(id),
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    let value = value.and_then(|value| {
        let Some(value) = problems.field("variant_id", Some(value)) else {
            refusals = crate::Refusal::Refused;
            return None;
        };
        if value.variant_id.as_str() != id {
            refusals = crate::Refusal::Refused;
            return problems.required("variant_id", None);
        }
        Some(Variant {
            variant_id: value.variant_id,
            exome: subset(value.exome, "exome", &mut problems, &mut refusals),
            genome: subset(value.genome, "genome", &mut problems, &mut refusals),
            joint: subset(value.joint, "joint", &mut problems, &mut refusals),
            va: problems.field("va", value.va).map(|value| Va {
                exome: cohorts(value.exome, "va.exome", &mut problems),
                genome: cohorts(value.genome, "va.genome", &mut problems),
            }),
        })
    });
    Mapped {
        refusals,
        value,
        problems: problems.list,
    }
}

type Counts = (Option<u64>, Option<u64>, Option<u64>, Option<u64>);

fn subset(
    value: Option<Field<raw::Subset>>,
    name: &str,
    problems: &mut Problems,
    refusals: &mut Refusal,
) -> Option<Subset> {
    let value = problems.field(name, value)?;
    let field = format!("{name}.filters");
    let filters = problems.field(&field, value.filters).map(|values| {
        values
            .into_iter()
            .filter_map(|value| problems.field(&field, Some(value)))
            .collect()
    });
    let ac = problems.field(&format!("{name}.ac"), value.ac);
    let an = problems.field(&format!("{name}.an"), value.an);
    if ac.zip(an).is_some_and(|(ac, an)| ac > an) {
        problems.required::<()>(&format!("{name}.counts"), None);
    }
    let homozygote_count =
        problems.field(&format!("{name}.homozygote_count"), value.homozygote_count);
    let hemizygote_count =
        problems.field(&format!("{name}.hemizygote_count"), value.hemizygote_count);
    let totals = (ac, an, homozygote_count, hemizygote_count);
    let populations = populations(value.populations, name, totals, problems, refusals);
    Some(Subset {
        ac,
        an,
        homozygote_count,
        hemizygote_count,
        filters,
        populations,
    })
}

fn checked_counts(group: &raw::Group) -> Option<Counts> {
    Some((
        checked_u64(group.ac.as_ref())?,
        checked_u64(group.an.as_ref())?,
        checked_u64(group.homozygote_count.as_ref())?,
        checked_u64(group.hemizygote_count.as_ref())?,
    ))
}

fn checked_u64(field: Option<&Field<u64>>) -> Option<Option<u64>> {
    match field {
        None => Some(None),
        Some(value) => value.as_ref().copied().map(Some),
    }
}

/// gnomAD v4 joint populations include an empty-id overall total row and identical repeat XX/XY rows.
fn joint_dedup_ids(
    native_groups: &[Field<raw::Group>],
) -> std::collections::BTreeSet<&'static str> {
    let mut repeatable = std::collections::BTreeSet::new();
    for key in ["XX", "XY"] {
        let mut seen: Option<Counts> = None;
        let mut count = 0usize;
        let mut consistent = true;
        for group in native_groups
            .iter()
            .filter_map(Field::as_ref)
            .filter(|g| g.id == key)
        {
            count += 1;
            match (seen, checked_counts(group)) {
                (_, None) => consistent = false,
                (None, Some(counts)) => seen = Some(counts),
                (Some(prev), Some(counts)) if prev != counts => consistent = false,
                (Some(_), Some(_)) => {}
            }
        }
        if count > 1 && consistent {
            repeatable.insert(key);
        }
    }
    repeatable
}

fn populations(
    value: Option<Field<Vec<Field<raw::Group>>>>,
    name: &str,
    totals: Counts,
    problems: &mut Problems,
    refusals: &mut Refusal,
) -> Vec<Group> {
    let field = format!("{name}.populations");
    let Some(native_groups) = problems.field(&format!("{field}.id"), value) else {
        return Vec::new();
    };
    let mut identities = std::collections::BTreeMap::new();
    for group in native_groups.iter().filter_map(Field::as_ref) {
        *identities.entry(group.id.clone()).or_insert(0usize) += 1;
    }
    let repeatable = if name == "joint" {
        joint_dedup_ids(&native_groups)
    } else {
        std::collections::BTreeSet::new()
    };
    let mut emitted_repeat = std::collections::BTreeSet::new();
    native_groups
        .into_iter()
        .enumerate()
        .filter_map(|(index, group)| {
            let group = problems.member(
                &format!("{field}.{index}.id"),
                group.value().ok_or(()),
                refusals,
            )?;
            if group.id.is_empty() {
                let redundant_joint_total = name == "joint"
                    && identities.get("") == Some(&1)
                    && checked_counts(&group) == Some(totals);
                if redundant_joint_total {
                    return None;
                }
                problems.member(&format!("{field}.{index}.id"), Err::<(), ()>(()), refusals)?;
            }
            let id = problems.member(
                &format!("{field}.{index}.id"),
                biodata::Text::new(group.id.as_str()).map_err(|_| ()),
                refusals,
            )?;
            let unique = identities.get(id.as_str()) == Some(&1);
            if !unique {
                if repeatable.contains(id.as_str()) {
                    if !emitted_repeat.insert(id.as_str().to_owned()) {
                        return None;
                    }
                } else {
                    problems.member(&format!("{field}.{}.id", id), Err::<(), ()>(()), refusals)?;
                }
            }
            let ac = problems.field(&format!("{field}.{}.ac", id), group.ac);
            let an = problems.field(&format!("{field}.{}.an", id), group.an);
            if ac.zip(an).is_some_and(|(ac, an)| ac > an) {
                problems.required::<()>(&format!("{field}.{}.counts", id), None);
            }
            let homozygote_count = problems.field(
                &format!("{field}.{}.homozygote_count", id),
                group.homozygote_count,
            );
            let hemizygote_count = problems.field(
                &format!("{field}.{}.hemizygote_count", id),
                group.hemizygote_count,
            );
            Some(Group {
                ac,
                an,
                homozygote_count,
                hemizygote_count,
                id,
            })
        })
        .collect()
}

fn cohorts(
    value: Option<Field<Vec<Field<raw::CohortFrequency>>>>,
    name: &str,
    problems: &mut Problems,
) -> Option<Vec<CohortFrequency>> {
    let value = problems.field(name, value)?;
    Some(
        value
            .into_iter()
            .filter_map(|value| {
                let value = problems.field(&format!("{name}.cohort.id"), Some(value))?;
                let derived_from = problems
                    .field(&format!("{name}.derivedFrom"), value.derived_from)
                    .map(|value| Derivation {
                        version: problems
                            .field(&format!("{name}.derivedFrom.version"), value.version),
                    });
                Some(CohortFrequency {
                    derived_from,
                    focus_allele_count: problems.field(
                        &format!("{name}.focusAlleleCount"),
                        value.focus_allele_count,
                    ),
                    locus_allele_count: problems.field(
                        &format!("{name}.locusAlleleCount"),
                        value.locus_allele_count,
                    ),
                    cohort: super::Cohort {
                        id: value.cohort.id,
                    },
                })
            })
            .collect(),
    )
}

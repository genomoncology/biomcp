//! Build BioData counts from one admitted allele; a release is kept only with matching totals.
use super::{CohortFrequency, Group, Subset, Variant};
use biodata::{
    Attribution, Build, GnomadCounts, GnomadPopulation, PopulationDataType, PopulationFrequency,
    PopulationSex, Text, VariantRef,
};
use biomcp_types::{Problem, Source};

/// Project the admitted allele into its BioData counts, joint totals and native groups.
pub(super) fn population(
    raw: &Variant,
    subject: Option<biodata::VariantId>,
    problems: &mut Vec<Problem>,
) -> super::Population {
    let subject = subject.map_or_else(
        || coordinate_subject(raw.variant_id.as_str()),
        |id| Ok(VariantRef::allele(id)),
    );
    let subject = match subject {
        Ok(subject) => Some(subject),
        Err(Unparsed) => {
            problems.push(unknown(raw, "subject"));
            None
        }
    };
    let mut project = |subset: &Subset, data_type, va: Option<&Vec<CohortFrequency>>, name| {
        let mut native = counts(subset, data_type, None);
        native.frequency = frequency(raw, subset, data_type, va, name, subject.as_ref(), problems);
        Box::new(native)
    };
    let va = raw.va.as_ref();
    let exome = raw.exome.as_ref().map(|s| {
        project(
            s,
            PopulationDataType::Exomes,
            va.and_then(|v| v.exome.as_ref()),
            "exome",
        )
    });
    let genome = raw.genome.as_ref().map(|s| {
        project(
            s,
            PopulationDataType::Genomes,
            va.and_then(|v| v.genome.as_ref()),
            "genome",
        )
    });
    let dataset_version = shared_release(raw, exome.as_deref(), genome.as_deref(), problems);
    super::Population {
        counts: {
            let mut record = GnomadPopulation::new(
                raw.variant_id.clone(),
                Text::from(super::DATASET_TEXT),
                Build::GRCh38,
            );
            record.dataset_version = dataset_version;
            record.exome = exome;
            record.genome = genome;
            record
        },
        joint: raw
            .joint
            .as_ref()
            .map(|subset| Box::new(counts(subset, PopulationDataType::Joint, None))),
        groups: groups(raw),
    }
}

fn unknown(raw: &Variant, field: &str) -> Problem {
    crate::mapped::problem(Source::Gnomad, Some(raw.variant_id.clone()), field)
}

/// The gnomAD variant key did not form a GRCh38 allele; the caller names the problem.
struct Unparsed;

fn coordinate_subject(id: &str) -> Result<VariantRef, Unparsed> {
    let input = id
        .parse::<biomcp_types::VariantInput>()
        .map_err(|_| Unparsed)?;
    let hgvs = match input.coordinate_validation(Build::GRCh38) {
        Some(hgvs) => hgvs,
        None => {
            let native = input.native_hgvs();
            let (chromosome, description) = native.split_once(':').ok_or(Unparsed)?;
            let chromosome = biodata::parse_chromosome(chromosome).map_err(|_| Unparsed)?;
            let accession = chromosome.accession(Build::GRCh38);
            format!("{accession}:{description}")
        }
    };
    hgvs.parse()
        .map(VariantRef::allele_hgvs)
        .map_err(|_| Unparsed)
}

/// Every native group of the joint, exome then genome dataset, in source order.
fn groups(raw: &Variant) -> Vec<GnomadCounts> {
    let mut groups = Vec::new();
    for (data_type, data) in [
        (PopulationDataType::Joint, &raw.joint),
        (PopulationDataType::Exomes, &raw.exome),
        (PopulationDataType::Genomes, &raw.genome),
    ] {
        if let Some(data) = data {
            for group in &data.populations {
                groups.push(counts(data, data_type, Some(group)));
            }
        }
    }
    groups
}

fn counts(raw: &Subset, data_type: PopulationDataType, group: Option<&Group>) -> GnomadCounts {
    let (ancestry_group, sex) = group.map_or((None, None), |group| stratum(&group.id));
    {
        let mut record = GnomadCounts::new(data_type);
        record.group_id = group.map(|g| g.id.clone());
        record.ancestry_group = ancestry_group;
        record.sex = sex;
        record.ac = group.map_or(raw.ac, |g| g.ac);
        record.an = group.map_or(raw.an, |g| g.an);
        record.homozygote_count = group.map_or(raw.homozygote_count, |g| g.homozygote_count);
        record.hemizygote_count = group.map_or(raw.hemizygote_count, |g| g.hemizygote_count);
        record.filters = raw.filters.clone().map(Into::into);
        record
    }
}

fn stratum(id: &Text) -> (Option<Text>, Option<PopulationSex>) {
    let (ancestry, sex) = match id.as_str() {
        "XX" => ("", Some(PopulationSex::Xx)),
        "XY" => ("", Some(PopulationSex::Xy)),
        id => id
            .strip_suffix("_XX")
            .map(|a| (a, Some(PopulationSex::Xx)))
            .or_else(|| id.strip_suffix("_XY").map(|a| (a, Some(PopulationSex::Xy))))
            .unwrap_or((id, None)),
    };
    if ancestry.is_empty() {
        return (None, sex);
    }
    // Source PopulationId keys and PopulationIdAndChromosome grammar:
    // https://github.com/broadinstitute/gnomad-browser/blob/db245371f1e572106bda8481ef0f9a6baac6c00d/dataset-metadata/gnomadPopulations.ts
    let known = [
        biodata::text!("afr"),
        biodata::text!("ami"),
        biodata::text!("amr"),
        biodata::text!("asj"),
        biodata::text!("eas"),
        biodata::text!("mid"),
        biodata::text!("eur"),
        biodata::text!("nfe"),
        biodata::text!("fin"),
        biodata::text!("oth"),
        biodata::text!("sas"),
        biodata::text!("rmi"),
        biodata::text!("remaining"),
        biodata::text!("eas_jpn"),
        biodata::text!("eas_kor"),
        biodata::text!("eas_oea"),
        biodata::text!("nfe_bgr"),
        biodata::text!("nfe_est"),
        biodata::text!("nfe_nwe"),
        biodata::text!("nfe_onf"),
        biodata::text!("nfe_seu"),
        biodata::text!("nfe_swe"),
    ];
    match known.into_iter().find(|code| code.as_str() == ancestry) {
        Some(code) => (Some(code), sex),
        None => (None, None),
    }
}

fn frequency(
    raw: &Variant,
    subset: &Subset,
    data_type: PopulationDataType,
    va: Option<&Vec<CohortFrequency>>,
    name: &str,
    subject: Option<&VariantRef>,
    problems: &mut Vec<Problem>,
) -> Option<PopulationFrequency> {
    if subset.ac.is_none() || subset.an.is_none() || rejected_release(name, problems) {
        return None;
    }
    if va.is_some_and(|rows| {
        rows.iter().any(|row| {
            row.cohort.id.as_str() == "ALL"
                && (row.focus_allele_count.is_none() || row.locus_allele_count.is_none())
        })
    }) {
        return None;
    }
    let (version, subject) = match checked(subset, va, name, subject) {
        Ok(value) => value,
        Err(field) => {
            // Preserve the existing source-level missing-release problem once.
            if !problems.iter().any(|p| p.field == field) {
                problems.push(unknown(raw, &field));
            }
            return None;
        }
    };
    let frequency = PopulationFrequency::new(
        subject.clone(),
        Build::GRCh38,
        Source::Gnomad.text(),
        version.clone(),
        {
            let mut record = Attribution::new(Source::Gnomad.text());
            record.record = Some(raw.variant_id.clone());
            record.release = Some(version);
            record
        },
    )
    .with_stratum(Some(data_type), None, None, None)
    .and_then(|frequency| frequency.with_counts(subset.ac, subset.an, None, None));
    match frequency {
        Ok(frequency) => Some(match &subset.filters {
            Some(filters) => frequency.with_filters(filters.clone().into()),
            None => frequency,
        }),
        Err(_) => {
            let field = format!("{name}.counts");
            if !problems
                .iter()
                .any(|problem| problem.field.as_ref() == field)
            {
                problems.push(unknown(raw, &field));
            }
            None
        }
    }
}

fn checked<'a>(
    subset: &Subset,
    va: Option<&'a Vec<CohortFrequency>>,
    name: &str,
    subject: Option<&'a VariantRef>,
) -> Result<(Text, &'a VariantRef), Box<str>> {
    let rows = va.ok_or_else(|| Box::<str>::from("dataset_version"))?;
    let mut totals = rows.iter().filter(|v| v.cohort.id.as_str() == "ALL");
    let row = totals
        .next()
        .ok_or_else(|| Box::<str>::from("dataset_version"))?;
    if totals.next().is_some() {
        return Err(format!("va.{name}.cohort").into());
    }
    if (row.focus_allele_count, row.locus_allele_count) != (subset.ac, subset.an) {
        return Err(format!("va.{name}.counts").into());
    }
    let version = row
        .derived_from
        .as_ref()
        .and_then(|d| d.version.clone())
        .ok_or_else(|| Box::<str>::from("dataset_version"))?;
    let subject = subject.ok_or_else(|| Box::<str>::from("subject"))?;
    Ok((version, subject))
}

// A rejected release value already names the cause; do not add dependent absence.
fn rejected_release(name: &str, problems: &[Problem]) -> bool {
    let prefix = format!("va.{name}.derivedFrom");
    problems.iter().any(|problem| {
        problem.field.as_ref() == prefix || problem.field.as_ref() == format!("{prefix}.version")
    })
}

/// Bind the query dataset to a release actually reported for both matching source totals.
/// gnomAD publishes no independent VA joint release: retain joint values without one.
fn shared_release(
    raw: &Variant,
    exome: Option<&GnomadCounts>,
    genome: Option<&GnomadCounts>,
    problems: &mut Vec<Problem>,
) -> Option<Text> {
    let exome = exome.and_then(|counts| counts.frequency.as_ref());
    let genome = genome.and_then(|counts| counts.frequency.as_ref());
    if let Some((exome, genome)) = exome.zip(genome)
        && exome.dataset_version() == genome.dataset_version()
    {
        return Some(exome.dataset_version().clone());
    }
    if raw.joint.is_some() {
        problems.push(unknown(raw, "joint.dataset_version"));
    }
    None
}

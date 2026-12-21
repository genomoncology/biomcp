//! Historical fragments retain their original spellings and unverified association.
use crate::{
    mapped::Problems,
    raw::{Field, OneOrMany},
};
use biodata::{Build, CosmicRecord, FiniteNumber, Text};
use biomcp_decode::BadReply;
use biomcp_types::{CosmicFragment, CosmicIdentity, Source};
use serde::Deserialize;

/// Turn a saved MyVariant variant reply that holds `_id` and `cosmic` into the BioData COSMIC
/// records it carries, with no network. BioMCP's COSMIC section maps the same field the same way;
/// a record without a COSMIC identifier is left out, and the one-based GRCh37 start and end become
/// a zero-based half-open interval.
pub fn to_cosmic(reply: &[u8]) -> Result<Vec<CosmicRecord>, crate::ConvertError> {
    let raw: Record = crate::convert::json(reply)?;
    let id = raw
        .id
        .and_then(Field::value)
        .ok_or(crate::ConvertError::Record)?;
    let mut problems = Problems {
        source: Source::MyVariant,
        record: crate::mapped::record(id.as_str()),
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    Ok(records(&id, raw.cosmic, &mut problems, &mut refusals)
        .into_iter()
        .map(|fragment| fragment.record)
        .collect())
}

fetch! {
use crate::Mapped;
use biomcp_fetch::{Arg, Input, Leg, PathSegment, Reply, RequestError};
use biomcp_types::VariantCosmic;
/// Read one exact aggregator record, without asserting its fragment's allele identity.
pub fn get(leg: &Leg<'_>, id: &str, build: Build) -> Result<Mapped<VariantCosmic>, RequestError> {
    let endpoint = super::VARIANT
        .clone()
        .with_segments(&[PathSegment::new(id)?]);
    let assembly = if build == Build::GRCh38 {
        "hg38"
    } else {
        "hg19"
    };
    let raw = leg
        .call(
            &endpoint,
            Input::Params(&[
                ("fields", Arg::Text("_id,cosmic")),
                ("assembly", Arg::Text(assembly)),
            ]),
            biomcp_fetch::Read::<Record>::json().cache_if(&|record| {
                record
                    .id
                    .as_ref()
                    .and_then(Field::as_ref)
                    .is_some_and(|given| given.as_str() == id)
            }),
        )?
        .value;
    let mut problems = Problems {
        source: Source::MyVariant,
        record: crate::mapped::record(id),
        list: Vec::new(),
    };
    let record_id = raw
        .id
        .and_then(Field::value)
        .filter(|given| given.as_str() == id);
    let mut refusals = crate::Refusal::None;
    let records = if let Some(record_id) = record_id {
        records(&record_id, raw.cosmic, &mut problems, &mut refusals)
    } else {
        refusals = crate::Refusal::Refused;
        problems.required::<()>("_id", None);
        Vec::new()
    };
    let components = if records.is_empty() {
        Vec::new()
    } else {
        let metadata = super::metadata::cosmic(leg)?;
        problems.list.extend(metadata.problems);
        metadata.value
    };
    Ok(Mapped {
        refusals,
        value: VariantCosmic {
            total: records.len() as u64,
            next: None,
            records: records.into(),
            components: components.into(),
        },
        problems: problems.list,
    })
}
impl Reply for Record {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}
}
#[derive(Deserialize)]
struct Record {
    #[serde(rename = "_id")]
    id: Option<Field<Text>>,
    cosmic: Option<Field<Rows>>,
}
#[derive(Deserialize)]
struct Row {
    cosmic_id: Option<Field<biodata::CosmicId>>,
    #[serde(rename = "ref")]
    reference: Option<Field<Text>>,
    alt: Option<Field<Text>>,
    chrom: Option<Field<Text>>,
    hg19: Option<Field<Hg19>>,
    mut_nt: Option<Field<Text>>,
    mut_freq: Option<Field<FiniteNumber>>,
    tumor_site: Option<Field<OneOrMany<Field<Text>>>>,
}
/// MyVariant's one-based inclusive GRCh37 start and end for a COSMIC record.
#[derive(Deserialize)]
struct Hg19 {
    start: u64,
    end: u64,
}
impl Hg19 {
    /// The same bases as a zero-based half-open GRCh37 interval on a primary chromosome.
    fn interval(&self, chromosome: Option<&Text>) -> Result<biodata::GenomicInterval, BadReply> {
        let chromosome: biodata::Chromosome = chromosome
            .ok_or(BadReply)?
            .as_str()
            .parse()
            .map_err(|_| BadReply)?;
        let start =
            u32::try_from(self.start.checked_sub(1).ok_or(BadReply)?).map_err(|_| BadReply)?;
        let end = u32::try_from(self.end).map_err(|_| BadReply)?;
        let span = biodata::Span0::new(start, end).map_err(|_| BadReply)?;
        Ok(biodata::GenomicInterval::new(
            Build::GRCh37,
            chromosome,
            span,
        ))
    }
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Rows {
    Many(Vec<Field<Row>>),
    One(Row),
    InvalidContainer(serde::de::IgnoredAny),
}

fn records(
    id: &Text,
    rows: Option<Field<Rows>>,
    problems: &mut Problems,
    refusals: &mut crate::Refusal,
) -> Vec<CosmicFragment> {
    let mut records = Vec::new();
    let rows = match problems.field("cosmic", rows) {
        Some(Rows::Many(rows)) => rows,
        Some(Rows::One(row)) => vec![Field::Value(row)],
        Some(Rows::InvalidContainer(_)) => {
            problems.required::<()>("cosmic.cosmic_id", None);
            return records;
        }
        None => return records,
    };
    for raw_row in rows {
        let Some(row) = problems.field("cosmic.cosmic_id", Some(raw_row)) else {
            *refusals = crate::Refusal::Refused;
            continue;
        };
        let Some(cosmic_id) = problems.required_field("cosmic.cosmic_id", row.cosmic_id) else {
            *refusals = crate::Refusal::Refused;
            continue;
        };
        let tumor_site = problems
            .field("cosmic.tumor_site", row.tumor_site)
            .into_iter()
            .flat_map(OneOrMany::values)
            .filter_map(|raw| problems.field("cosmic.tumor_site", Some(raw)))
            .collect();
        let chromosome = problems.field("cosmic.chrom", row.chrom);
        let hg19 = problems.field("cosmic.hg19", row.hg19).and_then(|hg19| {
            problems.optional("cosmic.hg19", Some(hg19.interval(chromosome.as_ref())))
        });
        records.push(CosmicFragment {
            myvariant_record: id.clone(),
            identity: CosmicIdentity::Unverified,
            record: {
                let mut record = CosmicRecord::new(cosmic_id);
                record.reference = problems.field("cosmic.ref", row.reference);
                record.alternate = problems.field("cosmic.alt", row.alt);
                record.chromosome = chromosome;
                record.hg19 = hg19;
                record.mut_nt = problems.field("cosmic.mut_nt", row.mut_nt);
                record.mut_freq = problems.field("cosmic.mut_freq", row.mut_freq);
                record.tumor_site = tumor_site;
                record
            },
        });
    }
    records
}

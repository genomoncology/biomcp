//! Read-only ClinGen Allele Registry resolution, without local allele repair.
use biomcp_fetch::Input;
mod annotations;
mod map;
mod normalization;
mod population;
mod raw;
use crate::quotas;
use biodata::Text;
use biomcp_fetch::{Arg, Endpoint, KeyUse, Leg, PathSegment, RequestError, SourceSpec};
use biomcp_types::{Source, VariantHeader};
pub use population::population_id;
use std::time::Duration;
/// ClinGen curated content is dedicated to the public domain under CC0.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "ClinGen curated content: CC0 1.0",
        url: "https://clinicalgenome.org/docs/terms-of-use/",
        usage: biomcp_types::Use::Open,
    },
    source: Source::AlleleRegistry,
    base: "https://reg.genome.network",
    key: KeyUse::None,
    quota: &quotas::ALLELE_REGISTRY,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
const ALLELE: Endpoint = SPEC
    .get("/allele")
    .json_rejections()
    .json_server_rejections()
    .fresh(biomcp_fetch::Freshness::Days(1));
const ALLELES: Endpoint = SPEC.get("/alleles").fresh(biomcp_fetch::Freshness::Days(1));
const FIELDS: &str = "none+@id+communityStandardTitle+genomicAlleles+transcriptAlleles.MANE+externalRecords.dbSNP+externalRecords.ClinVarVariations";
const PROTEIN_FIELDS: &str = "none+@id+type+aminoAcidAlleles.matchingRegisteredTranscripts.@id";
/// Checked service result including a source validation code.
#[derive(Debug)]
pub enum Resolution {
    /// Source-resolved canonical identity.
    Found(Box<crate::Mapped<VariantHeader>>),
    /// Source rejected the unchanged notation.
    Rejected(Text),
    /// A native record identity was refused with its scoped field problem.
    Refused(Vec<biomcp_types::Problem>),
}
/// Resolve unchanged HGVS through the declared GET endpoint.
pub fn hgvs(leg: &Leg<'_>, input: &str) -> Result<Resolution, RequestError> {
    let protein = is_protein_hgvs(input);
    let raw = read_fields(leg, input, false, fields(protein))?;
    if protein && raw.protein_identity().is_ok() {
        return Err(biomcp_fetch::SourceError {
            source: Source::AlleleRegistry,
            reason: biomcp_types::Reason::OutOfScope,
            status: None,
            tls_cause: None,
            retry_after: None,
        }
        .into());
    }
    Ok(map::allele(raw, None))
}
/// Qualify a chromosome alias on the explicit build and resolve its unchanged description.
pub fn chromosome_hgvs(
    leg: &Leg<'_>,
    input: &str,
    build: biodata::Build,
) -> Result<Resolution, RequestError> {
    hgvs(leg, &qualify(input, Some(build))?)
}
/// Read a canonical source record directly, without another resolver.
pub fn by_id(leg: &Leg<'_>, input: &str) -> Result<Resolution, RequestError> {
    Ok(map::allele(read(leg, input, true)?, Some(input)))
}
/// Find the registry alleles that state one exact ClinVar variation as their own record.
/// Rows that do not carry that variation are left out; no other resolver is consulted.
pub fn by_clinvar(leg: &Leg<'_>, variation: u64) -> Result<Vec<Resolution>, RequestError> {
    by_external_id(leg, "ClinVar.variationId", variation, "clinvar:")
}
/// Find the registry alleles that state the requested dbSNP ID.
pub fn by_rsid(leg: &Leg<'_>, rs: u64) -> Result<Vec<Resolution>, RequestError> {
    by_external_id(leg, "dbSNP.rs", rs, "rs")
}
fn by_external_id(
    leg: &Leg<'_>,
    parameter: &str,
    number: u64,
    prefix: &str,
) -> Result<Vec<Resolution>, RequestError> {
    let id = number.to_string();
    let reply = leg
        .call(
            &ALLELES,
            Input::Params(&[(parameter, Arg::Text(&id)), ("fields", Arg::Text(FIELDS))]),
            biomcp_fetch::Read::<raw::Alleles>::json(),
        )?
        .value;
    let expected = format!("{prefix}{id}");
    Ok(reply
        .0
        .into_iter()
        .map(|allele| map::allele(allele, None))
        .filter(|row| match row {
            Resolution::Found(row) => row
                .value
                .identity
                .ids
                .iter()
                .any(|id| id.to_string() == expected),
            _ => true,
        })
        .collect())
}
fn read(leg: &Leg<'_>, input: &str, by_id: bool) -> Result<raw::Allele, RequestError> {
    read_fields(leg, input, by_id, FIELDS)
}
fn read_fields(
    leg: &Leg<'_>,
    input: &str,
    by_id: bool,
    fields: &str,
) -> Result<raw::Allele, RequestError> {
    let endpoint = if by_id {
        ALLELE.clone().with_segments(&[PathSegment::new(input)?])
    } else {
        ALLELE.clone()
    };
    let mut params = vec![("fields", Arg::Text(fields))];
    if !by_id {
        params.insert(0, ("hgvs", Arg::Text(input)));
    }
    let protein = fields == PROTEIN_FIELDS;
    let reply = leg
        .call(
            &endpoint,
            Input::Params(&params),
            biomcp_fetch::Read::<raw::Allele>::json().cache_if(&|r| {
                r.error_type.is_none()
                    && if protein {
                        r.protein_identity().is_ok()
                    } else {
                        r.identity(by_id.then_some(input)).is_ok()
                    }
            }),
        )?
        .value;
    Ok(reply)
}

/// Preserve the registry's own mapped forms and validation rejection.
pub fn normalize(
    leg: &Leg<'_>,
    input: &str,
    build: Option<biodata::Build>,
) -> Result<crate::Mapped<biomcp_types::NormalizationResult>, RequestError> {
    let qualified = qualify(input, build)?;
    let protein = is_protein_hgvs(&qualified);
    let raw = read_fields(leg, &qualified, false, fields(protein))?;
    Ok(normalization::map(raw, protein))
}

fn is_protein_hgvs(input: &str) -> bool {
    input
        .split_once(':')
        .is_some_and(|(_, description)| description.starts_with("p."))
}

fn fields(protein: bool) -> &'static str {
    if protein { PROTEIN_FIELDS } else { FIELDS }
}

// CAR GET accepts reference-qualified HGVS. Bind only the explicit chromosome alias
// through the shared reference table; leave the genomic description unchanged.
fn qualify(input: &str, build: Option<biodata::Build>) -> Result<String, RequestError> {
    let Some((chromosome, description)) = input
        .split_once(':')
        .filter(|(name, _)| name.starts_with("chr"))
    else {
        return Ok(input.into());
    };
    let build = build.ok_or(biomcp_fetch::bad_reply(Source::AlleleRegistry, None))?;
    let chromosome = biodata::parse_chromosome(chromosome)
        .map_err(|_| biomcp_fetch::bad_reply(Source::AlleleRegistry, None))?;
    Ok(format!("{}:{description}", chromosome.accession(build)))
}

/// Complete source policy and command declaration.
pub(crate) mod decl;

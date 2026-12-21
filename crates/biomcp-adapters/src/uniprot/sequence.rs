//! An alternative sequence is admitted only under its exact native FASTA identity.
use super::SPEC;
use biodata::{AminoAcids, ProteinAudit, ProteinSequence, UniProtIsoform};
use biomcp_fetch::{Freshness, Leg, RequestError};
use biomcp_fetch::{Input, Read};
use biomcp_types::Reason;
/// Retrieve a direct alternative sequence; never construct it from displayed coordinates.
pub fn sequence(leg: &Leg<'_>, id: &UniProtIsoform) -> Result<ProteinSequence, RequestError> {
    let ep = SPEC
        .get("")
        .with_path(format!("/uniprotkb/{id}.fasta"))?
        .bytes(1024 * 1024)
        .identity_encoding()
        .stall_retry(super::STALL_LIMIT)
        .fresh(Freshness::Days(7));
    let bytes = leg
        .call(
            &ep,
            Input::Params(&[]),
            Read::bytes().validate_body(&|bytes| parse(bytes, id).map(|_| ())),
        )
        .map(|received| received.value.0)?;
    parse(&bytes, id).map_err(|reason| {
        RequestError::Source(biomcp_fetch::SourceError {
            source: biomcp_types::Source::UniProt,
            reason,
            status: None,
            tls_cause: None,
            retry_after: None,
        })
    })
}
fn parse(bytes: &[u8], id: &UniProtIsoform) -> Result<ProteinSequence, Reason> {
    let text = std::str::from_utf8(bytes).map_err(|_| Reason::BadReply)?;
    let mut lines = text.lines();
    let header = lines.next().ok_or(Reason::BadReply)?;
    let mut fields = header.splitn(3, '|');
    let database = fields.next().ok_or(Reason::BadReply)?;
    let taxonomy = fields
        .next()
        .filter(|accession| *accession == id.as_str())
        .and_then(|_| fields.next())
        .and_then(|details| {
            details
                .split_whitespace()
                .find_map(|field| field.strip_prefix("OX="))
        })
        .ok_or(Reason::BadReply)?;
    let taxon = taxonomy.parse::<u32>().map_err(|_| Reason::BadReply)?;
    if taxon == 0 {
        return Err(Reason::BadReply);
    }
    match database {
        ">sp" if taxon == super::HUMAN => {}
        ">sp" | ">tr" => return Err(Reason::OutOfScope),
        _ => return Err(Reason::BadReply),
    }
    let sequence = lines.collect::<String>();
    let sequence = AminoAcids::new(&sequence).map_err(|_| Reason::BadReply)?;
    let length = u32::try_from(sequence.as_str().len()).map_err(|_| Reason::BadReply)?;
    Ok(ProteinSequence::new(
        id.clone(),
        sequence,
        length,
        ProteinAudit::default(),
    ))
}

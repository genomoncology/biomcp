//! Public conversion of a saved AlphaGenome scoring exchange: the request BioMCP sent and its reply.
use super::{SCORE_LIMITS, ScoreRequest, proto};
use crate::ConvertError;
use biodata::AlphaGenomeValue;
use prost::Message;

/// Turn a saved AlphaGenome `ScoreVariant` exchange into BioData score values, with no network.
///
/// The reply decodes only against its request, which names the variant and the scorer order, so
/// both are given: `request` is the serialized `ScoreVariantRequest` BioMCP sent, and `reply` is
/// the response body as gRPC frames it, each message behind a zero flag byte and a four-byte
/// big-endian length. The result holds one list per requested scorer, in the request's order
/// (gene-mask RNA-seq, gene-mask splice sites, center-mask DNase), each in AlphaGenome's
/// row-major tensor order. A value whose track or gene metadata AlphaGenome sent malformed, or
/// whose scorer group names another variant, is left out, as BioMCP leaves it out. The reply is
/// held to the same bounds as a live one, and a request BioMCP would not have sent is refused.
pub fn to_values(request: &[u8], reply: &[u8]) -> Result<Vec<Vec<AlphaGenomeValue>>, ConvertError> {
    let request = sent(request)?;
    let mut envelope = request.decoder(SCORE_LIMITS)?;
    biomcp_decode::grpc::messages(reply, SCORE_LIMITS, |message| envelope.admit(message))
        .map_err(|_| ConvertError::Decode)?;
    let scored = envelope.reply().map_err(|_| ConvertError::Decode)?;
    scored
        .groups
        .iter()
        .map(|group| group.values(0, group.scalars()))
        .collect::<Result<_, _>>()
        .map_err(ConvertError::from)
}

/// Rebuild the request from its variant and require the same bytes, so the scorer order the
/// values are read against is the one BioMCP sends.
fn sent(bytes: &[u8]) -> Result<ScoreRequest, ConvertError> {
    SCORE_LIMITS
        .check_request(bytes)
        .map_err(|_| ConvertError::Decode)?;
    let request = proto::ScoreVariantRequest::decode(bytes).map_err(|_| ConvertError::Decode)?;
    let variant = request.variant.ok_or(ConvertError::Decode)?;
    let chromosome = variant
        .chromosome
        .strip_prefix("chr")
        .ok_or(ConvertError::Decode)?
        .parse::<biodata::Chromosome>()
        .map_err(|_| ConvertError::Decode)?;
    let rebuilt = ScoreRequest::checked(
        biodata::Build::GRCh38,
        chromosome,
        variant.position,
        &variant.reference_bases,
        &variant.alternate_bases,
    )
    .ok_or(ConvertError::Decode)?;
    if rebuilt.bytes() != bytes {
        return Err(ConvertError::Decode);
    }
    Ok(rebuilt)
}

//! Encode AlphaGenome requests and admit complete bounded provider replies.
//!
//! Without the fetch layer, the module holds the request encoding, the bounded stream decoder and
//! the value mapping, for the public conversion.
mod convert;
mod envelope_budget;
#[cfg(feature = "fetch")]
pub(crate) mod key_check;
mod preflight;
mod proto;
mod request_variant;
mod score;
mod score_envelope;
mod score_metadata;
mod score_reply;
mod score_values;
mod tensor;
mod wire;
use biomcp_decode::grpc::{CodecError, Limits};
pub use convert::to_values;
pub use score::{SCORE_SCHEMA, ScoreRequest};
pub use score_envelope::{SCORE_LIMITS, ScoreEnvelope};
pub use score_reply::{ScoreGroup, ScoreReply};
pub use tensor::{DataType, Tensor, TensorStream};

#[cfg(feature = "fetch")]
mod execute;
#[cfg(feature = "fetch")]
pub use execute::score;

#[cfg(feature = "fetch")]
use biomcp_fetch::{Credential, KeyPlace, KeyUse, SecretName, SourceSpec};
#[cfg(feature = "fetch")]
/// Publisher policy shared by variant scoring and credential checks.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::AlphaGenome,
    terms: biomcp_fetch::Terms {
        name: "AlphaGenome API terms",
        url: "https://alphagenome.google/terms",
        usage: biomcp_types::Use::Licensed,
    },
    base: "https://gdmscience.googleapis.com",
    key: KeyUse::Required(Credential {
        tier: biomcp_types::KeyTier::NoFallback,
        secret: SecretName::AlphaGenomeApiKey,
        place: KeyPlace::Header("x-goog-api-key"),
    }),
    quota: &crate::quotas::ALPHAGENOME,
    deadline: std::time::Duration::from_secs(120),
    command_budget: None,
};
#[cfg(feature = "fetch")]
/// Ruled legacy scorer method, admitted only after complete checked terminal success.
pub const SCORE_VARIANT: biomcp_fetch::grpc::GrpcEndpoint = SPEC
    .grpc(score::SCORE_VARIANT)
    .bounded(SCORE_LIMITS)
    .checked(SCORE_SCHEMA, biomcp_fetch::Freshness::Never);

#[cfg(feature = "fetch")]
/// Complete source policy and command declaration.
pub(crate) mod decl;

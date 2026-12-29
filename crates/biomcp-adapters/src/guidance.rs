//! Reviewed guidance for source outcomes and command help.
use biomcp_fetch::{KeyHolder, RejectedKey, SecretName};
use biomcp_types::{Reason, Source, SourceNotice};
/// Explain a source deadline without inferring an outage or a provider completion guarantee.
pub fn deadline(source: Source) -> Option<&'static str> {
    crate::decl::decl(source).guidance.deadline
}
pub use crate::vaers::decl::WONDER_QUOTA;
/// Tell the key's owner that its publisher refused it. A hosted server's own key has no owner to tell.
pub fn rejected_key(key: RejectedKey) -> Option<SourceNotice> {
    let publisher = match key.name {
        SecretName::NcbiApiKey => "NCBI",
        SecretName::OpenfdaApiKey => "openFDA",
        SecretName::NciApiKey => "NCI",
        SecretName::SemanticScholarApiKey => "Semantic Scholar",
        SecretName::AlphaGenomeApiKey | SecretName::OncokbApiKey | SecretName::OrcidAccessToken => {
            return None;
        }
    };
    let word = crate::decl::key_name(key.name);
    let message = match key.holder {
        KeyHolder::Local => format!(
            "{publisher} rejected your saved API key. Check it with `biomcp key check {word}`, or delete it with `biomcp key remove {word}`."
        ),
        KeyHolder::Environment => format!(
            "{publisher} rejected the API key in {}. Check it with `biomcp key check {word}`, or correct or unset that variable.",
            key.name.environment()
        ),
        KeyHolder::Caller => format!(
            "{publisher} rejected your saved API key. Check or delete it in your account settings."
        ),
        KeyHolder::Server => return None,
    };
    Some(SourceNotice::RequestGuidance {
        data_date: None,
        message: message.into(),
        retry_after_seconds: None,
    })
}
/// Explain a reported source reason when it has reviewed guidance.
pub fn notices(
    source: Source,
    reason: Option<Reason>,
    retry: Option<std::time::Duration>,
) -> Vec<SourceNotice> {
    let message = match reason {
        Some(Reason::DeadlineExceeded) => deadline(source),
        Some(Reason::RateLimited) if retry.is_none_or(|delay| delay.is_zero()) => {
            Some("The source rate-limited this request.")
        }
        Some(Reason::RateLimited) => {
            Some("The source rate-limited this request; retry after the reported delay.")
        }
        Some(Reason::LocalQuota) => crate::decl::decl(source).guidance.quota,
        Some(Reason::NotStated) if source == Source::PmcOa => {
            Some("PMC lists no license for this article, so BioMCP won't read its text.")
        }
        Some(Reason::BadReply) if source == Source::PmcOa => {
            Some("BioMCP could not validate the reply from PMC Open Access.")
        }
        Some(Reason::Unavailable) if source == Source::InterPro => Some(
            "InterPro refused this request or could not be reached. It refuses requests when it is busy; ask again in a few minutes.",
        ),
        Some(Reason::NotFound) if source == Source::MyDisease => {
            Some(crate::mydisease::ABSENCE_SCOPE)
        }
        Some(Reason::OutOfScope) if source == Source::Seer => Some(crate::seer::SITE_SCOPE),
        Some(Reason::OutOfScope) if source == Source::AlleleRegistry => Some(
            "The registry returned a protein allele. This lookup requires a genomic allele. \
             Use variant normalize --source car to see the registry's protein-level matches.",
        ),
        Some(Reason::OutOfScope) if source == Source::MyVariant => Some(
            "MyVariant returned an allele with uncertain genomic bounds. This lookup requires exact genomic coordinates.",
        ),
        Some(Reason::TooLarge) if source == Source::AlphaGenome => Some(
            "AlphaGenome's scoring reply exceeded BioMCP's bounds for message size, total bytes or metadata rows.",
        ),
        _ => None,
    };
    message
        .map(|message| SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: retry.map(|d| d.as_secs() + u64::from(d.subsec_nanos() != 0)),
        })
        .into_iter()
        .collect()
}

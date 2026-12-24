//! Recognize a publisher's refusal of the key a request carried.
use crate::{KeyUse, Leg, RequestError, SecretName, prepared::Prepared};
use biomcp_types::Reason;
use serde_json::Value;

/// A key its publisher refused, described without the key or any publisher text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RejectedKey {
    /// The refused credential.
    pub name: SecretName,
    /// The refusal, in fixed words.
    pub detail: &'static str,
    /// Who can replace the key.
    pub holder: KeyHolder,
}

/// Where the refused key came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyHolder {
    /// The person running BioMCP on their own machine, who saved it in the settings.
    Local,
    /// The person running BioMCP on their own machine, who set its environment variable.
    Environment,
    /// The hosted caller, who saved it in their account.
    Caller,
    /// The hosted server, whose key a caller can neither see nor change.
    Server,
}

/// The one test for a rejected key, which `key check` and ordinary replies share.
fn refusal(name: SecretName, status: u16, body: &[u8]) -> Option<&'static str> {
    if !(400..500).contains(&status) || status == 429 {
        return None;
    }
    let says = |pointer: &str, words: &[&str]| {
        serde_json::from_slice::<Value>(body).is_ok_and(|body| {
            body.pointer(pointer)
                .and_then(Value::as_str)
                .is_some_and(|text| words.contains(&text))
        })
    };
    match name {
        // The second wording answers a key of the wrong shape.
        SecretName::NcbiApiKey
            if says("/error", &["API key invalid", "API key not wellformed"]) =>
        {
            return Some("API key invalid");
        }
        SecretName::OpenfdaApiKey if says("/error/code", &["API_KEY_INVALID"]) => {
            return Some("API_KEY_INVALID");
        }
        SecretName::NcbiApiKey
        | SecretName::OpenfdaApiKey
        | SecretName::NciApiKey
        | SecretName::SemanticScholarApiKey => {}
        SecretName::AlphaGenomeApiKey | SecretName::OncokbApiKey | SecretName::OrcidAccessToken => {
            return None;
        }
    }
    match status {
        401 => Some("Unauthorized"),
        403 => Some("Forbidden"),
        _ => None,
    }
}

impl Leg<'_> {
    /// Contain a reply, first noting whether it refuses the key this request sent.
    /// A publisher may repeat the key as it refuses it. That body is still withheld, but the
    /// failure then says `rejected`, which is what happened.
    pub(crate) fn contain_reply(
        &self,
        prepared: &Prepared,
        response: &impl serde::Serialize,
        body: &[u8],
        status: u16,
    ) -> Result<(), RequestError> {
        let contained = self.contain_response(prepared, response, body, status);
        let Some(rejected) = self.rejected_key(prepared, body, status) else {
            return contained;
        };
        self.report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .rejected_key = Some(rejected);
        contained.map_err(|_| self.failure(Reason::Rejected, Some(status)).into())
    }

    fn rejected_key(&self, prepared: &Prepared, body: &[u8], status: u16) -> Option<RejectedKey> {
        let (KeyUse::Optional(credential) | KeyUse::Required(credential)) = self.spec.key else {
            return None;
        };
        // A publisher's file link is read without the source's key.
        if !self.keyed() || prepared.publisher {
            return None;
        }
        let name = credential.secret;
        Some(RejectedKey {
            name,
            detail: refusal(name, status, body)?,
            holder: if !self.fetch.is_hosted() {
                if self.fetch.secrets.environment_supplied(name) {
                    KeyHolder::Environment
                } else {
                    KeyHolder::Local
                }
            } else if self.fetch.secrets.caller_supplied(name) {
                KeyHolder::Caller
            } else {
                KeyHolder::Server
            },
        })
    }
}

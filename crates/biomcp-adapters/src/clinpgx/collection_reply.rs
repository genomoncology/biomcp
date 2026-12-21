//! Decode ClinPGx collection replies and validate its explicit no-match envelope.
use crate::raw::Field;
use biomcp_fetch::{BadReply, Reply};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "status", content = "data", rename_all = "lowercase")]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
pub(super) enum Collection<T> {
    Success(Vec<Field<T>>),
    Fail(NoMatch),
}

#[derive(Deserialize)]
pub(super) struct NoMatch {
    errors: [NoMatchError; 1],
}

#[derive(Deserialize)]
struct NoMatchError {
    message: Box<str>,
}

impl<T: serde::de::DeserializeOwned> Reply for Collection<T> {
    fn check(&self) -> Result<(), BadReply> {
        match self {
            Self::Success(_) => Ok(()),
            Self::Fail(reply) => (reply.errors[0].message.as_ref()
                == "No results matching criteria.")
                .then_some(())
                .ok_or(BadReply),
        }
    }

    fn check_status(&self, status: u16) -> Result<(), BadReply> {
        match (self, status) {
            (Self::Success(_), 200..=299) | (Self::Fail(_), 404) => Ok(()),
            _ => Err(BadReply),
        }
    }
}

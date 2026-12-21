//! Bounded UTF-8 XML replies and ordered inline text.
use crate::Reply;
use std::borrow::Cow;

pub use biomcp_decode::xml::MixedText;

#[derive(Clone, Copy)]
pub(crate) enum Codec {
    Json,
    JsonText,
    Xml,
    Bytes(&'static str),
    Probe,
}
impl Codec {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Json => "application/json",
            Self::JsonText => "text/plain",
            Self::Xml => "application/xml",
            Self::Bytes(media) => media,
            Self::Probe => "*/*",
        }
    }
    pub(crate) fn accepts(self, media: &str) -> bool {
        let mut parts = media.split(';');
        let name = parts.next().unwrap_or("").trim().to_ascii_lowercase();
        match self {
            Self::Bytes(_) => true,
            Self::Probe => true,
            Self::Json | Self::JsonText => {
                // STRING serves its JSON API as text/json (checked 2026-11-17).
                name == "application/json"
                    || name == "text/json"
                    || name.starts_with("application/") && name.ends_with("+json")
                    || matches!(self, Self::JsonText) && name == "text/plain"
            }
            Self::Xml => {
                (name == self.name()
                    || name == "text/xml"
                    || name.starts_with("application/") && name.ends_with("+xml"))
                    && parts.all(|part| {
                        let Some((key, value)) = part.split_once('=') else {
                            return true;
                        };
                        !key.trim().eq_ignore_ascii_case("charset")
                            || value.trim().trim_matches('"').eq_ignore_ascii_case("utf-8")
                    })
            }
        }
    }
}

/// Strict XML media and UTF-8 charset admission for source policies.
pub fn accepts_media(media: &str) -> bool {
    Codec::Xml.accepts(media)
}

/// An XML reply selects its raw decoding at the document boundary.
/// Ordinary fields use serde by default. Mixed elements use `MixedText::from_xml`.
pub trait XmlReply: Reply {
    /// Admit source media while ordinary XML keeps strict UTF-8 admission.
    fn accepts_media(media: &str) -> bool {
        accepts_media(media)
    }
    /// Convert source encoding before shared XML validation and cache admission.
    fn normalize_body<'a>(_media: &str, body: &'a [u8]) -> Cow<'a, [u8]> {
        Cow::Borrowed(body)
    }

    /// Decode raw XML without exposing parser messages to the caller.
    fn decode_xml(xml: &str) -> Result<Self, crate::BadReply> {
        biomcp_decode::xml::decode(xml)
    }
}

#[cfg(test)]
#[path = "xml_tests.rs"]
mod tests;

#[derive(serde::Deserialize)]
pub(crate) struct Probe;
impl Reply for Probe {
    fn check(&self) -> Result<(), crate::BadReply> {
        Ok(())
    }
}
#[derive(Debug, serde::Deserialize)]
/// Original bytes returned by a checked binary read.
pub struct Bytes(pub Vec<u8>);
impl Reply for Bytes {
    fn check(&self) -> Result<(), crate::BadReply> {
        Ok(())
    }
    fn check_status(&self, status: u16) -> Result<(), crate::BadReply> {
        // Binary callers retrieve complete resources and never send Range requests.
        if status == 200 {
            Ok(())
        } else {
            Err(crate::BadReply)
        }
    }
}

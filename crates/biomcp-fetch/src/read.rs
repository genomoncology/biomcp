//! Response decoding and request-bound admission options.
use crate::{
    Reply,
    xml::{Bytes, Codec, Probe, XmlReply},
};
use std::borrow::Cow;

type BodyCheck<'a> = dyn Fn(&[u8]) -> Result<(), biomcp_types::Reason> + 'a;
type ReplyCheck<'a, T> = dyn Fn(&T) -> Result<(), crate::BadReply> + 'a;
type RangeCheck<'a, T> = dyn Fn(&T, crate::ContentRange, u16) -> Result<(), crate::BadReply> + 'a;
type BodyFilter<'a> = dyn Fn(&[u8]) -> Result<Vec<u8>, crate::BadReply> + 'a;
type BodyNormalizer = for<'a> fn(&str, &'a [u8]) -> Cow<'a, [u8]>;
/// Options shared by live, replay and cached response reads.
pub struct Read<'a, T> {
    pub(crate) diagnostic_inputs: Option<(crate::Identities, String)>,
    validate: Option<&'a BodyCheck<'a>>,
    check: Option<&'a ReplyCheck<'a, T>>,
    cache_if: Option<&'a dyn Fn(&T) -> bool>,
    codec: Codec,
    xml_media: Option<fn(&str) -> bool>,
    normalize_body: Option<BodyNormalizer>,
    filter_body: Option<&'a BodyFilter<'a>>,
    pub(crate) cache_revision: Option<&'static str>,
    pub(crate) limit: Option<u64>,
    pub(crate) overflow_reason: biomcp_types::Reason,
    pub(crate) json_rejections: bool,
    pub(crate) json_server_rejections: bool,
    pub(crate) json_absence: bool,
    pub(crate) json_see_other: bool,
    octet_stream: Option<&'static str>,
    /// A bundle-set part records its bytes under the set's limits, not the ordinary binary cap.
    pub(crate) set_part: bool,
    pub(crate) cache_only: bool,
    pub(crate) part_length: Option<&'a dyn Fn(u64)>,
    /// Where a live set part's body goes instead of memory (1664). The reply is then empty.
    pub(crate) file: Option<&'a std::fs::File>,
    parse: fn(&[u8]) -> Option<T>,
    range_check: Option<&'a RangeCheck<'a, T>>,
}
impl<T> std::fmt::Debug for Read<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Read")
            .field("media", &self.codec.name())
            .field("limit", &self.limit)
            .finish_non_exhaustive()
    }
}
impl<'a, T: Reply> Read<'a, T> {
    /// Use only a checked cache entry, even when transport is enabled.
    pub fn cache_only(mut self) -> Self {
        self.cache_only = true;
        self
    }

    /// Remove disallowed source fields before decoding, recording or cache admission.
    /// The same policy applies to existing cached bytes without refetching them.
    pub fn filter_body(mut self, filter: &'a BodyFilter<'a>) -> Self {
        self.filter_body = Some(filter);
        self
    }
    pub(crate) fn filtered_body<'b>(
        &self,
        body: &'b [u8],
    ) -> Result<Cow<'b, [u8]>, crate::BadReply> {
        self.filter_body.map_or_else(
            || Ok(Cow::Borrowed(body)),
            |filter| filter(body).map(Cow::Owned),
        )
    }
    /// Give a changed stored representation a fresh cache identity while keeping the wire request and replay identity.
    pub fn cache_revision(mut self, revision: &'static str) -> Self {
        self.cache_revision = Some(revision);
        self
    }
    /// Check request-bound identity before cache admission and every reuse.
    pub fn check(mut self, check: &'a ReplyCheck<'a, T>) -> Self {
        self.check = Some(check);
        self
    }
    /// Decode exactly one JSON string containing the typed reply.
    pub fn json_string() -> Self {
        let mut read = Self::json();
        read.parse = |body| {
            let inner: String = serde_json::from_slice(body).ok()?;
            serde_json::from_str(&inner).ok()
        };
        read
    }
    /// Check provider-given count, bounds and status with each response.
    pub fn counted(mut self, check: &'a RangeCheck<'a, T>) -> Self {
        self.range_check = Some(check);
        self
    }
    pub(crate) fn exact_count(&self) -> bool {
        self.range_check.is_some()
    }
    /// Set a bounded observation and its overflow reason.
    pub fn bounded(mut self, limit: u64, overflow: biomcp_types::Reason) -> Self {
        self.limit = Some(limit);
        self.overflow_reason = overflow;
        self
    }
    /// Validate the original bytes before decoding and cache admission.
    pub fn validate_body(mut self, check: &'a BodyCheck<'a>) -> Self {
        self.validate = Some(check);
        self
    }
    /// Attach explicit discovery inputs to request observations.
    pub fn inputs(mut self, ids: crate::Identities, parameter: &str) -> Self {
        self.diagnostic_inputs = Some((ids, parameter.into()));
        self
    }

    pub(crate) fn decodes_error_status(&self, status: u16) -> bool {
        match status {
            303 => self.json_see_other,
            400 | 422 => self.json_rejections,
            404 => self.json_absence,
            _ => false,
        }
    }

    pub(crate) fn decodes_server_rejection(&self, status: u16) -> bool {
        status == 500 && self.json_server_rejections
    }

    pub(crate) fn decode_response(
        &self,
        body: &[u8],
        range: Option<&str>,
        status: u16,
    ) -> Option<T> {
        let reply = self.decode(body)?;
        reply.check_status(status).ok()?;
        if let Some(check) = self.range_check {
            check(&reply, range.and_then(crate::ContentRange::parse)?, status).ok()?;
        }
        Some(reply)
    }

    /// Decode a checked native JSON reply.
    pub fn json() -> Self {
        Self {
            codec: Codec::Json,
            xml_media: None,
            normalize_body: None,
            filter_body: None,
            cache_revision: None,
            validate: None,
            check: None,
            cache_if: None,
            range_check: None,
            diagnostic_inputs: None,
            octet_stream: None,
            set_part: false,
            cache_only: false,
            part_length: None,
            file: None,
            limit: None,
            overflow_reason: biomcp_types::Reason::TooLarge,
            json_rejections: false,
            json_server_rejections: false,
            json_absence: false,
            json_see_other: false,
            parse: |body| serde_json::from_slice(body).ok(),
        }
    }
    /// Decode native JSON served as text/plain with the same typed checks.
    pub fn json_text() -> Self {
        let mut read = Self::json();
        read.codec = Codec::JsonText;
        read
    }

    /// Decode checked XML with source media and encoding rules.
    pub fn xml() -> Self
    where
        T: XmlReply,
    {
        Self {
            codec: Codec::Xml,
            xml_media: Some(T::accepts_media),
            normalize_body: Some(T::normalize_body),
            filter_body: None,
            cache_revision: None,
            validate: None,
            check: None,
            cache_if: None,
            range_check: None,
            diagnostic_inputs: None,
            octet_stream: None,
            set_part: false,
            cache_only: false,
            part_length: None,
            file: None,
            limit: None,
            overflow_reason: biomcp_types::Reason::TooLarge,
            json_rejections: false,
            json_server_rejections: false,
            json_absence: false,
            json_see_other: false,
            parse: |body| T::decode_xml(biomcp_decode::xml::document(body)?).ok(),
        }
    }
    /// Admit only replies accepted by this predicate to cache.
    pub fn cache_if(mut self, predicate: &'a dyn Fn(&T) -> bool) -> Self {
        self.cache_if = Some(predicate);
        self
    }
    pub(crate) fn cacheable(&self, reply: &T) -> bool {
        self.cache_if.is_none_or(|predicate| predicate(reply))
    }
    pub(crate) fn validate(&self, bytes: &[u8]) -> Result<(), biomcp_types::Reason> {
        self.validate.map_or(Ok(()), |check| check(bytes))
    }
    pub(crate) fn binary(&self) -> bool {
        matches!(self.codec, Codec::Bytes(_))
    }
    pub(crate) fn octet_stream(mut self, accepted: Option<&'static str>) -> Self {
        self.octet_stream = accepted;
        self
    }
    pub(crate) fn name(&self) -> &'static str {
        self.codec.name()
    }
    pub(crate) fn accepts(&self, media: &str) -> bool {
        self.xml_media
            .map_or_else(|| self.codec.accepts(media), |accepts| accepts(media))
            || self.octet_stream.is_some_and(|accepted| {
                media
                    .split(';')
                    .next()
                    .is_some_and(|value| value.trim().eq_ignore_ascii_case(accepted))
            })
    }
    pub(crate) fn normalized_body<'b>(&self, media: &str, body: &'b [u8]) -> Cow<'b, [u8]> {
        self.normalize_body
            .map_or(Cow::Borrowed(body), |normalize| normalize(media, body))
    }
    pub(crate) fn decode(&self, body: &[u8]) -> Option<T> {
        let reply = (self.parse)(body)?;
        reply.check().ok()?;
        if let Some(check) = self.check {
            check(&reply).ok()?;
        }
        Some(reply)
    }
}

impl Read<'_, Probe> {
    pub(crate) fn probe() -> Self {
        Self {
            codec: Codec::Probe,
            xml_media: None,
            normalize_body: None,
            filter_body: None,
            cache_revision: None,
            validate: None,
            check: None,
            cache_if: None,
            range_check: None,
            diagnostic_inputs: None,
            limit: None,
            overflow_reason: biomcp_types::Reason::TooLarge,
            json_rejections: false,
            json_server_rejections: false,
            json_absence: false,
            json_see_other: false,
            octet_stream: None,
            set_part: false,
            cache_only: false,
            part_length: None,
            file: None,
            parse: |_| Some(Probe),
        }
    }
}

impl<'a> Read<'a, Bytes> {
    /// Select the declared binary document media.
    pub fn document_media(mut self, media: crate::DocumentMedia) -> Self {
        self.codec = Codec::Bytes(media.media());
        self
    }
    /// Record and replay these bytes as one part of a bundle set (0906).
    pub(crate) fn set_part(mut self) -> Self {
        self.set_part = true;
        self
    }

    /// Read opaque bytes under an explicit bound.
    pub fn bytes() -> Self {
        Self {
            codec: Codec::Bytes("application/octet-stream"),
            xml_media: None,
            normalize_body: None,
            filter_body: None,
            cache_revision: None,
            validate: None,
            check: None,
            cache_if: None,
            range_check: None,
            diagnostic_inputs: None,
            octet_stream: None,
            set_part: false,
            cache_only: false,
            part_length: None,
            file: None,
            limit: None,
            overflow_reason: biomcp_types::Reason::TooLarge,
            json_rejections: false,
            json_server_rejections: false,
            json_absence: false,
            json_see_other: false,
            parse: |body| Some(Bytes(body.to_vec())),
        }
    }
}

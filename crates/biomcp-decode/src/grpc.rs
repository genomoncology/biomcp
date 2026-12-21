//! Bounded gRPC stream decoding: allocation limits, message framing and ZSTD expansion.
//!
//! The fetch layer's transport and BioMCP's public conversions share these, so a saved stream is
//! held to the same bounds as a live one.
use std::io::Read;

/// gRPC's length-prefixed message header: one compression flag byte and a four-byte length.
pub const FRAME_BYTES: usize = 5;
/// The most calls a transport queue may hold. The fetch crate proves at build time that this is
/// its semaphore's permit ceiling, so this crate need not link the async runtime.
pub const MAX_QUEUED_CALLS: usize = usize::MAX >> 3;

/// A codec failure never contains provider bytes or metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodecError {
    /// The supplied bounds cannot describe a finite supported allocation.
    Limits,
    /// The message violates the schema, ordering or configured resource bounds.
    BadReply,
}
impl std::fmt::Display for CodecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Limits => "grpc.limits",
            Self::BadReply => "grpc.bad_reply",
        })
    }
}
impl std::error::Error for CodecError {}

/// Explicit per-stream bounds. Defaults support synthetic fixtures, not provider workloads.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Maximum credential-free serialized request bytes.
    pub request_bytes: usize,
    /// Maximum bytes of one encoded protobuf message.
    pub message_bytes: usize,
    /// Maximum cumulative encoded protobuf bytes across a stream.
    pub wire_bytes: usize,
    /// Maximum number of descriptors plus chunks.
    pub messages: usize,
    /// Maximum dimensions in a tensor.
    pub rank: usize,
    /// Maximum value of each nonnegative dimension.
    pub dimension: usize,
    /// Maximum chunks announced by one descriptor.
    pub chunks: usize,
    /// Maximum cumulative expanded tensor bytes across a stream.
    pub expanded_bytes: usize,
    /// Maximum combined name/value bytes of response headers or trailers.
    pub metadata_bytes: usize,
    /// Maximum number of metadata fields in either response phase.
    pub metadata_fields: usize,
    /// Maximum calls waiting for the single in-flight stream.
    pub queued_calls: usize,
    /// Maximum live streams owned by the runtime.
    pub in_flight_streams: usize,
    /// Maximum HTTP/2 connection and stream receive window.
    pub h2_window: u32,
    /// Maximum ZSTD window as a base-two logarithm.
    pub zstd_window_log: u32,
}
impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}
impl Limits {
    /// Shared synthetic defaults, available to endpoint ceiling declarations.
    pub const DEFAULT: Self = Self {
        request_bytes: 64 * 1024,
        message_bytes: 1024 * 1024,
        wire_bytes: 8 * 1024 * 1024,
        messages: 256,
        rank: 8,
        dimension: 1024 * 1024,
        chunks: 64,
        expanded_bytes: 8 * 1024 * 1024,
        zstd_window_log: 23,
        metadata_bytes: 8192,
        metadata_fields: 64,
        queued_calls: 4,
        in_flight_streams: 2,
        h2_window: 65_535,
    };
    /// Intersect source ceilings with caller bounds; no field can expand its caller limit.
    pub fn minimum(self, ceiling: Self) -> Self {
        Self {
            request_bytes: self.request_bytes.min(ceiling.request_bytes),
            message_bytes: self.message_bytes.min(ceiling.message_bytes),
            wire_bytes: self.wire_bytes.min(ceiling.wire_bytes),
            messages: self.messages.min(ceiling.messages),
            rank: self.rank.min(ceiling.rank),
            dimension: self.dimension.min(ceiling.dimension),
            chunks: self.chunks.min(ceiling.chunks),
            expanded_bytes: self.expanded_bytes.min(ceiling.expanded_bytes),
            metadata_bytes: self.metadata_bytes.min(ceiling.metadata_bytes),
            metadata_fields: self.metadata_fields.min(ceiling.metadata_fields),
            queued_calls: self.queued_calls.min(ceiling.queued_calls),
            in_flight_streams: self.in_flight_streams.min(ceiling.in_flight_streams),
            h2_window: self.h2_window.min(ceiling.h2_window),
            zstd_window_log: self.zstd_window_log.min(ceiling.zstd_window_log),
        }
    }
    /// Validate explicit allocation bounds before decoding a stream.
    pub fn check(self) -> Result<Self, CodecError> {
        let values = [
            self.request_bytes,
            self.message_bytes,
            self.wire_bytes,
            self.messages,
            self.rank,
            self.dimension,
            self.chunks,
            self.expanded_bytes,
            self.metadata_bytes,
            self.metadata_fields,
            self.queued_calls,
            self.in_flight_streams,
        ];
        if values.iter().any(|v| *v == 0 || *v > isize::MAX as usize)
            || self.queued_calls > MAX_QUEUED_CALLS
            || self.request_bytes > (u32::MAX as usize).saturating_sub(FRAME_BYTES)
            || self.h2_window == 0
            || self.h2_window > 16 * 1024 * 1024
            || self.metadata_bytes > u32::MAX as usize
            || self.dimension > i32::MAX as usize
            || !(10..=30).contains(&self.zstd_window_log)
        {
            return Err(CodecError::Limits);
        }
        Ok(self)
    }
    /// Reject an encoded request before ownership or queue admission.
    pub fn check_request(&self, bytes: &[u8]) -> Result<(), CodecError> {
        self.check()?;
        if bytes.len() > self.request_bytes {
            return Err(CodecError::BadReply);
        }
        Ok(())
    }
}

/// Decode exactly one frame under the configured window and the sink's output bound.
pub fn decompress(
    bytes: &[u8],
    window_log: u32,
    mut sink: impl FnMut(&[u8]) -> Result<(), CodecError>,
) -> Result<(), CodecError> {
    let mut decoder = zstd::stream::read::Decoder::with_buffer(bytes)
        .map_err(|_| CodecError::BadReply)?
        .single_frame();
    decoder
        .window_log_max(window_log)
        .map_err(|_| CodecError::BadReply)?;
    let mut buffer = [0u8; 4096];
    loop {
        let count = decoder
            .read(&mut buffer)
            .map_err(|_| CodecError::BadReply)?;
        if count == 0 {
            break;
        }
        sink(buffer.get(..count).ok_or(CodecError::BadReply)?)?;
    }
    if !decoder.finish().is_empty() {
        return Err(CodecError::BadReply);
    }
    Ok(())
}

/// Split a gRPC response body into its messages, in order, under the stream's limits.
///
/// Each message follows gRPC's header: a zero flag byte, since the transport negotiates no
/// message compression, and a four-byte big-endian length. The message count, each message's
/// length and the cumulative framed bytes are held to `limits` as a live stream's are.
pub fn messages(
    body: &[u8],
    limits: Limits,
    mut consume: impl FnMut(&[u8]) -> Result<(), crate::BadReply>,
) -> Result<(), crate::BadReply> {
    let (mut rest, mut count, mut wire) = (body, 0usize, 0usize);
    while !rest.is_empty() {
        let (header, tail) = rest.split_at_checked(FRAME_BYTES).ok_or(crate::BadReply)?;
        let [flag, length @ ..] = header else {
            return Err(crate::BadReply);
        };
        let length = usize::try_from(u32::from_be_bytes(
            length.try_into().map_err(|_| crate::BadReply)?,
        ))
        .map_err(|_| crate::BadReply)?;
        count = count.checked_add(1).ok_or(crate::BadReply)?;
        wire = wire
            .checked_add(length)
            .and_then(|n| n.checked_add(FRAME_BYTES))
            .ok_or(crate::BadReply)?;
        if *flag != 0
            || count > limits.messages
            || wire > limits.wire_bytes
            || length > limits.message_bytes
        {
            return Err(crate::BadReply);
        }
        let (message, tail) = tail.split_at_checked(length).ok_or(crate::BadReply)?;
        consume(message)?;
        rest = tail;
    }
    Ok(())
}

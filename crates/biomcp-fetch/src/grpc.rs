//! Execute bounded streaming RPCs with checked admission and recording.
pub(super) use biomcp_decode::grpc::FRAME_BYTES;
pub use biomcp_decode::grpc::{CodecError, Limits};
// The shared bounds name these transport constants without linking the transport.
const _: () = assert!(
    FRAME_BYTES == tonic::codec::HEADER_SIZE,
    "the shared frame header is tonic's"
);
const _: () = assert!(
    biomcp_decode::grpc::MAX_QUEUED_CALLS == tokio::sync::Semaphore::MAX_PERMITS,
    "the shared queue ceiling is the semaphore's"
);
mod checked;
mod persistence;
pub(crate) mod spool;
pub use checked::StreamDecoder;
mod connect;
mod control;
mod dns;
mod h2_service;
mod raw_codec;
mod rpc;
mod rpc_call;
mod worker;
pub use rpc::GrpcEndpoint;
pub(crate) use worker::Worker;

#[cfg(test)]
#[path = "../tests/grpc_worker/shutdown.rs"]
mod shutdown_tests;

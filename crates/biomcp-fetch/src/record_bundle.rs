//! Capture and recover a checked single-file bundle.
use super::{Exchange, MAX_BUNDLE_FILE_BYTES, RecordError, Recordings, Request, sidecar};
use biomcp_types::Source;

impl Recordings {
    pub(crate) fn append_bundle(
        &self,
        source: Source,
        key: &[u8; 32],
        url: &str,
        exchange: Exchange,
    ) -> Result<(), RecordError> {
        self.append_bounded(
            source,
            key,
            url,
            Request::Get,
            exchange,
            (MAX_BUNDLE_FILE_BYTES, sidecar::limit(false)),
        )
    }

    pub(crate) fn captured_bundle(
        &self,
        source: Source,
        key: &[u8; 32],
        revision: &str,
    ) -> Result<Vec<u8>, RecordError> {
        let Self::Capture(capture) = self else {
            return Err(RecordError::Missing);
        };
        let sequences = capture
            .sequences
            .lock()
            .map_err(|_| RecordError::Io(std::io::ErrorKind::Other))?;
        let digest = revision
            .strip_prefix("sha256:")
            .ok_or(RecordError::Malformed)?;
        sequences
            .get(&(source, *key))
            .and_then(|recording| {
                recording
                    .exchanges
                    .iter()
                    .rev()
                    .map(|exchange| exchange.body.bytes())
                    .find(|body| crate::bundle::bundle_sha256(body) == digest)
            })
            .map(<[u8]>::to_vec)
            .ok_or(RecordError::Missing)
    }
}

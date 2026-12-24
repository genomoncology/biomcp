//! Bounded source response reads shared by ordinary and counted JSON.
use crate::{Leg, request::Failure};
use biomcp_types::Reason;
use std::io::{Read, Seek, Write};
impl Leg<'_> {
    pub(crate) fn read_body(
        &self,
        response: &mut ureq::http::Response<ureq::Body>,
        status: u16,
        recording: bool,
        limit: u64,
        overflow_reason: Reason,
    ) -> Result<Vec<u8>, Failure> {
        let mut body = Vec::new();
        if recording || (200..300).contains(&status) {
            response
                .body_mut()
                .as_reader()
                .take(limit + 1)
                .read_to_end(&mut body)
                .map_err(|error| self.unread(error, status))?;
            if body.len() as u64 > limit {
                return Err(Failure::Local(
                    self.failure(overflow_reason, Some(status)).into(),
                ));
            }
        }
        self.report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .downloaded_bytes += body.len() as u64;
        Ok(body)
    }
    /// Write the body to `file` as it arrives, replacing what an earlier attempt left there.
    pub(crate) fn save_body(
        &self,
        response: &mut ureq::http::Response<ureq::Body>,
        status: u16,
        limit: u64,
        overflow_reason: Reason,
        mut file: &std::fs::File,
    ) -> Result<(), Failure> {
        let local = |_| Failure::Local(crate::CacheError::Filesystem.into());
        file.set_len(0).map_err(local)?;
        file.rewind().map_err(local)?;
        let mut reader = response.body_mut().as_reader();
        let mut buffer = vec![0_u8; 64 * 1024];
        let mut bytes = 0_u64;
        loop {
            let read = match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(read) => read,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(self.unread(error, status)),
            };
            bytes += read as u64;
            if bytes > limit {
                return Err(Failure::Local(
                    self.failure(overflow_reason, Some(status)).into(),
                ));
            }
            let chunk = buffer.get(..read).ok_or_else(|| {
                Failure::Local(self.failure(Reason::BadReply, Some(status)).into())
            })?;
            file.write_all(chunk).map_err(local)?;
        }
        self.report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .downloaded_bytes += bytes;
        Ok(())
    }
    fn unread(&self, error: std::io::Error, status: u16) -> Failure {
        let reason = if error.kind() == std::io::ErrorKind::TimedOut
            || self.budget().expired()
            || matches!(ureq::Error::from(error), ureq::Error::Timeout(_))
        {
            Reason::DeadlineExceeded
        } else {
            Reason::BadReply
        };
        Failure::Local(self.failure(reason, Some(status)).into())
    }
    /// Open the second gzip layer under the same bound as the first.
    pub(crate) fn inner_gzip(
        &self,
        body: Vec<u8>,
        status: u16,
        limit: u64,
        overflow_reason: Reason,
    ) -> Result<Vec<u8>, Failure> {
        if !body.starts_with(&[0x1f, 0x8b]) {
            return Ok(body);
        }
        let mut plain = Vec::new();
        flate2::read::MultiGzDecoder::new(body.as_slice())
            .take(limit + 1)
            .read_to_end(&mut plain)
            .map_err(|_| Failure::Local(self.failure(Reason::BadReply, Some(status)).into()))?;
        if plain.len() as u64 > limit {
            return Err(Failure::Local(
                self.failure(overflow_reason, Some(status)).into(),
            ));
        }
        Ok(plain)
    }
}

//! Keep completed live downloads until their whole set publishes.
use super::{
    Row,
    download_part::PartFile,
    set::{BundlePart, BundleSet},
};
use crate::{CacheError, Leg, Mode, RequestError};
use biomcp_types::Reason;
use std::{
    fs::File,
    io::{Cursor, Read, Seek, Write},
};

/// One part's bytes, on disk in a live sync, else in memory.
pub(super) enum PartBody {
    Held(Cursor<Vec<u8>>),
    Saved(File, u64),
}
impl PartBody {
    pub(super) fn bytes(&self) -> u64 {
        match self {
            Self::Held(body) => body.get_ref().len() as u64,
            Self::Saved(_, bytes) => *bytes,
        }
    }
    /// Add the whole body to `digest`, then go back to its start.
    pub(super) fn digest(&mut self, digest: &mut sha2::Sha256) -> Result<(), CacheError> {
        let local = |_| CacheError::Filesystem;
        let mut buffer = vec![0_u8; 64 * 1024];
        loop {
            let read = self.read(&mut buffer).map_err(local)?;
            let Some(chunk) = buffer.get(..read).filter(|chunk| !chunk.is_empty()) else {
                break;
            };
            sha2::Digest::update(digest, chunk);
        }
        match self {
            Self::Held(body) => body.rewind(),
            Self::Saved(file, _) => file.rewind(),
        }
        .map_err(local)
    }
}
impl Read for PartBody {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Held(body) => body.read(buf),
            Self::Saved(file, _) => file.read(buf),
        }
    }
}

#[derive(Default)]
pub(super) struct Parts(Vec<PartFile>);

impl Parts {
    pub(super) fn holder(&self) -> Option<&str> {
        self.0.first().map(|download| download.holder.as_str())
    }

    /// The oldest retrieval among the parts, so a reused part never reads as newer than it is.
    pub(super) fn retrieved_at(&self) -> i64 {
        self.0
            .iter()
            .filter_map(|download| download.retrieved_at)
            .fold(crate::cache::now(), i64::min)
    }

    pub(super) fn read<R: Row>(
        &mut self,
        leg: &Leg<'_>,
        set: &BundleSet<R>,
        part: &BundlePart,
        limit: u64,
        fetch: impl FnOnce(Option<&File>) -> Result<Vec<u8>, RequestError>,
    ) -> Result<PartBody, RequestError> {
        if !matches!(leg.fetch.mode, Mode::Live { .. }) {
            return fetch(None).map(|body| PartBody::Held(Cursor::new(body)));
        }
        // The first part's lease also lets stored readers detect the active set sync.
        let key = if set
            .parts
            .first()
            .is_some_and(|first| first.name == part.name)
        {
            set.name.to_owned()
        } else {
            format!("{}/{}", set.name, part.name)
        };
        let url = format!("{}{}", set.spec.base.trim_end_matches('/'), part.path);
        let mut download = PartFile::claim(leg, &key, &url, set.fresh, !leg.fresh, false)?;
        let body = save_body(&mut download, leg, limit, fetch);
        self.0.push(download);
        body
    }

    pub(super) fn finish(self, leg: &Leg<'_>, published: bool) {
        if let Ok(cache) = leg.bundle_cache() {
            for download in self.0.into_iter().rev() {
                let discard = published || !download.part.complete();
                let _ = download.finish(cache, discard);
            }
        }
    }

    pub(super) fn reject_last(&mut self) {
        if let Some(download) = self.0.last_mut() {
            download.part.total = None;
        }
    }
}

fn save_body(
    download: &mut PartFile,
    leg: &Leg<'_>,
    limit: u64,
    fetch: impl FnOnce(Option<&File>) -> Result<Vec<u8>, RequestError>,
) -> Result<PartBody, RequestError> {
    let local = |_| CacheError::Filesystem;
    if download.part.complete() {
        if download.part.bytes > limit {
            return Err(leg.failure(Reason::TooLarge, None).into());
        }
    } else {
        // The body is empty when the transport wrote it to the file itself.
        let body = fetch(Some(download.file.as_file()))?;
        download.file.write_all(&body).map_err(local)?;
        download.part.bytes = download.file.as_file().metadata().map_err(local)?.len();
        download.part.total = Some(download.part.bytes);
    }
    // This handle shares the download's lock, and is only read from here on.
    let mut file = download.file.as_file().try_clone().map_err(local)?;
    file.rewind().map_err(local)?;
    Ok(PartBody::Saved(file, download.part.bytes))
}

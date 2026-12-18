//! Keep completed live downloads until their whole set publishes.
use super::{
    Row,
    download_part::PartFile,
    set::{BundlePart, BundleSet},
};
use crate::{CacheError, Leg, Mode, RequestError};
use biomcp_types::Reason;
use std::io::{Read, Seek, Write};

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
        fetch: impl FnOnce() -> Result<Vec<u8>, RequestError>,
    ) -> Result<Vec<u8>, RequestError> {
        if !matches!(leg.fetch.mode, Mode::Live { .. }) {
            return fetch();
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
        let body = read_body(&mut download, leg, limit, fetch);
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

fn read_body(
    download: &mut PartFile,
    leg: &Leg<'_>,
    limit: u64,
    fetch: impl FnOnce() -> Result<Vec<u8>, RequestError>,
) -> Result<Vec<u8>, RequestError> {
    if download.part.complete() {
        if download.part.bytes > limit {
            return Err(leg.failure(Reason::TooLarge, None).into());
        }
        let mut body = Vec::new();
        download.file.rewind().map_err(|_| CacheError::Filesystem)?;
        download
            .file
            .read_to_end(&mut body)
            .map_err(|_| CacheError::Filesystem)?;
        return Ok(body);
    }
    let body = fetch()?;
    download
        .file
        .write_all(&body)
        .map_err(|_| CacheError::Filesystem)?;
    download.part.bytes = body.len() as u64;
    download.part.total = Some(download.part.bytes);
    Ok(body)
}

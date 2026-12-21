//! Own a bundle transfer file and reuse the previous holder’s recorded bytes.
use super::store::{Meta, Part, create_part};
use crate::{CacheError, Deadline, Freshness, Leg, RequestError, cache::Cache};
use biomcp_types::Reason;
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub(super) fn reset(file: &mut tempfile::NamedTempFile, part: &mut Part) -> Result<(), CacheError> {
    file.as_file_mut()
        .set_len(0)
        .map_err(|_| CacheError::Filesystem)?;
    file.seek(SeekFrom::Start(0))
        .map_err(|_| CacheError::Filesystem)?;
    part.bytes = 0;
    part.etag = None;
    part.total = None;
    Ok(())
}
pub(super) fn strong(etag: Option<&str>) -> bool {
    etag.is_some_and(|e| {
        e.starts_with('"')
            && e.ends_with('"')
            && e.len() > 2
            && !e.contains('\r')
            && !e.contains('\n')
    })
}
pub(super) fn header(response: &ureq::http::Response<ureq::Body>, name: &str) -> Option<String> {
    response
        .headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
}
pub(super) fn range(value: &str) -> Option<(u64, u64, u64)> {
    let (span, total) = value.strip_prefix("bytes ")?.split_once('/')?;
    let (start, end) = span.split_once('-')?;
    let (start, end, total) = (start.parse().ok()?, end.parse().ok()?, total.parse().ok()?);
    (start <= end && end < total).then_some((start, end, total))
}
pub(super) fn conditional(
    part: &Part,
    old: Option<&Meta>,
) -> Result<Vec<(&'static str, String)>, CacheError> {
    let mut headers = Vec::new();
    if part.bytes > 0 {
        headers.push(("Range", format!("bytes={}-", part.bytes)));
        headers.push(("If-Match", part.etag.clone().ok_or(CacheError::Internal)?));
    } else if let Some(old) = old {
        if let Some(etag) = &old.etag {
            headers.push(("If-None-Match", etag.clone()));
        } else if let Some(date) = &old.modified {
            headers.push(("If-Modified-Since", date.clone()));
        }
    }
    Ok(headers)
}

/// The second its bytes were retrieved, when a completed file is still fresh enough to publish.
fn retrieved_while_fresh(file: &fs::File, fresh: Freshness) -> Option<(SystemTime, i64)> {
    let modified = file.metadata().ok()?.modified().ok()?;
    let now = crate::cache::now();
    let retrieved = i64::try_from(modified.duration_since(UNIX_EPOCH).ok()?.as_secs())
        .ok()?
        .min(now);
    let window = i64::try_from(fresh.seconds()?).ok()?;
    (retrieved.saturating_add(window) > now).then_some((modified, retrieved))
}

fn resume(
    prior: Option<Part>,
    download: &mut PartFile,
    fresh: Freshness,
    reuse: bool,
    resume_tsv: bool,
) -> Result<(), CacheError> {
    if let Some(prior) = prior {
        let input = fs::File::open(&prior.path).ok().filter(|_| reuse);
        // A completed file is published without asking the publisher again, so it is
        // reused only while a copy retrieved when it was would still be fresh.
        let retrieved = input
            .as_ref()
            .filter(|_| prior.complete())
            .and_then(|input| retrieved_while_fresh(input, fresh));
        let partial = !prior.complete() && resume_tsv && strong(prior.etag.as_deref());
        if let Some(input) = input
            && prior.bytes > 0
            && (retrieved.is_some() || partial)
        {
            let copied = std::io::copy(&mut input.take(prior.bytes), &mut download.file)
                .map_err(|_| CacheError::Filesystem)?;
            if copied == prior.bytes {
                download.part.bytes = copied;
                download.part.etag = prior.etag;
                download.part.total = prior.total;
                if let Some((modified, at)) = retrieved {
                    download
                        .file
                        .as_file()
                        .set_modified(modified)
                        .map_err(|_| CacheError::Filesystem)?;
                    download.retrieved_at = Some(at);
                }
            } else {
                reset(&mut download.file, &mut download.part)?;
            }
        }
        // claim transfers the validated predecessor's file to this holder.
        if let Err(error) = fs::remove_file(prior.path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            return Err(CacheError::Filesystem);
        }
    }
    Ok(())
}

pub(super) struct PartFile {
    name: String,
    pub holder: String,
    pub file: tempfile::NamedTempFile,
    pub part: Part,
    /// When a reused completed file was first retrieved.
    pub retrieved_at: Option<i64>,
}

impl PartFile {
    pub(super) fn claim(
        leg: &Leg<'_>,
        name: &str,
        url: &str,
        fresh: Freshness,
        reuse: bool,
        resume_tsv: bool,
    ) -> Result<Self, RequestError> {
        let cache = leg.bundle_cache()?;
        fs::create_dir_all(&cache.1).map_err(|_| CacheError::Filesystem)?;
        let file = create_part(&cache.1)?;
        let holder = file
            .path()
            .file_name()
            .ok_or(CacheError::Internal)?
            .to_string_lossy()
            .into_owned();
        let path = file.path().to_string_lossy().into_owned();
        let lease = crate::cache::now().saturating_add(
            i64::try_from(leg.fetch.config.sync_budget.as_secs())
                .unwrap_or(i64::MAX)
                .saturating_add(1),
        );
        let prior = match cache.claim(name, url, &holder, &path, lease, leg.budget()) {
            Err(CacheError::Busy) if cache.syncing(name, leg.budget())? => {
                return Err(leg.failure(Reason::Syncing, None).into());
            }
            result => result?,
        };
        let mut download = Self {
            name: name.to_owned(),
            holder,
            file,
            part: Part {
                path,
                bytes: 0,
                etag: None,
                total: None,
            },
            retrieved_at: None,
        };
        resume(prior, &mut download, fresh, reuse, resume_tsv)?;
        Ok(download)
    }

    /// Release the lease, retaining the file only for a matching transfer.
    pub(super) fn finish(mut self, cache: &Cache, discard: bool) -> Result<(), RequestError> {
        let cleanup = Deadline::start(Duration::from_secs(1), None);
        if discard {
            cache.discard(&self.name, &self.holder, cleanup)?;
        } else if cache.retain(&self.name, &self.holder, &self.part, cleanup)? {
            self.file.disable_cleanup(true);
        }
        Ok(())
    }
}

impl Leg<'_> {
    pub(super) fn lost_transfer(&self, name: &str) -> Result<crate::SourceError, RequestError> {
        let active = self.bundle_cache()?.syncing(name, self.budget())?;
        let reason = if active {
            Reason::Syncing
        } else {
            Reason::Unavailable
        };
        Ok(self.failure(reason, None))
    }
}

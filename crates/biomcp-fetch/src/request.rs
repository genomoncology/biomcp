use crate::read::Read;
use crate::record::{Body, Exchange};
use crate::{Arg, Endpoint, Leg, Reply, RequestError, SourceError};
use crate::{InputError, declaration::Method, prepared::Prepared};
use biomcp_types::Reason;
use std::time::{Duration, Instant};

pub(crate) struct Decoded<T> {
    pub(crate) reply: T,
    pub(crate) status: u16,
    pub(crate) body: Vec<u8>,
    pub(crate) fetched: Option<i64>,
    pub(crate) content_range: Option<String>,
    pub(crate) pagination: Option<crate::Pagination>,
}
#[derive(serde::Serialize)]
pub(crate) struct Wire {
    fetched: Option<i64>,
    pub(crate) status: u16,
    pub(crate) content_type: String,
    content_range: Option<String>,
    pagination: Option<crate::Pagination>,
    #[serde(skip)] // Raw and decoded body scanning stays separate from metadata.
    pub(crate) body: Vec<u8>,
    retry_after: Option<Duration>,
}
pub(crate) enum Failure {
    Transport(ureq::Error),
    Local(RequestError),
}

/// A body read that runs out of time is already a source failure; a send is still a transport one.
/// Live stalls overlap inside `hedged_call`; a replayed stall arrives here as a first try that timed out.
fn timed_out(exchange: &Result<Wire, Failure>) -> bool {
    match exchange {
        Err(Failure::Transport(ureq::Error::Timeout(_))) => true,
        Err(Failure::Local(RequestError::Source(error))) => {
            error.reason == Reason::DeadlineExceeded
        }
        _ => false,
    }
}

impl Leg<'_> {
    /// Probe declared reachability through the same bounded transport, quota and replay policy.
    /// Probe replies never enter the checked data cache.
    pub fn probe(&self, ep: &Endpoint, input: crate::Input<'_>) -> Result<(), RequestError> {
        let mut ep = ep.clone().fresh(crate::Freshness::Never);
        // Reachability is one observation, never a retrying data request.
        ep.idempotent = false;
        self.call(&ep, input, Read::probe()).map(|_| ())
    }

    pub(crate) fn parameters<T: Reply>(
        &self,
        ep: &Endpoint,
        params: &[(&str, Arg<'_>)],
        codec: Read<T>,
    ) -> Result<(T, crate::ReplyMetadata), RequestError> {
        self.validate(ep, false)?;
        let url = if ep.publisher {
            ep.path.to_string()
        } else {
            format!("{}{}", self.spec.base.trim_end_matches('/'), ep.path)
        };
        let (url, body) = if matches!(ep.method, Method::Get | Method::Head) {
            (
                crate::retry::canonical(&url, params, self.spec.key),
                Vec::new(),
            )
        } else {
            (
                url,
                crate::prepared::form(params, self.spec.key, self.fetch.config.max_body)?,
            )
        };
        let mut prepared = Prepared::new(url, body, ep.method, ep.idempotent);
        prepared.outgoing = params
            .iter()
            .filter_map(|(name, value)| match value {
                Arg::Contact(secret) => {
                    Some(((*name).to_owned(), crate::Secret::new(secret.value())))
                }
                _ => None,
            })
            .collect();
        self.send(ep, prepared, codec)
    }

    pub(crate) fn failure(&self, reason: Reason, status: Option<u16>) -> SourceError {
        SourceError {
            source: self.spec.source,
            reason,
            status,
            tls_cause: None,
            retry_after: None,
        }
    }

    pub(crate) fn quota_failure(&self, delay: Duration) -> SourceError {
        let mut error = self.failure(Reason::LocalQuota, None);
        error.retry_after = Some(delay);
        error
    }

    pub(crate) fn check_source(&self) -> Result<(), RequestError> {
        if self.fetch.disabled(self.spec.source) {
            return Err(SourceError::disabled(self.spec.source).into());
        }
        if let crate::KeyUse::Required(credential) | crate::KeyUse::Optional(credential) =
            self.spec.key
            && self.fetch.secrets.invalid(credential.secret)
        {
            return Err(InputError::CredentialEncoding.into());
        }
        if self.no_key {
            return Err(self.failure(Reason::NoKey, None).into());
        }
        if self.wrong_clock {
            return Err(self.failure(Reason::Rejected, None).into());
        }
        Ok(())
    }
    pub(crate) fn validate(&self, ep: &Endpoint, json_body: bool) -> Result<(), RequestError> {
        self.check_source()?;
        if !std::ptr::eq(self.spec, ep.spec) {
            return Err(self.failure(Reason::Rejected, None).into());
        }
        if (ep.method == Method::Json) != json_body {
            return Err(InputError::Method.into());
        }
        if ep.publisher {
            self.spec.admit(&ep.path, true)?;
            let uri = ep
                .path
                .parse::<ureq::http::Uri>()
                .map_err(|_| InputError::Path)?;
            if self
                .fetch
                .config
                .network
                .requires_proxy(self.fetch.config.proxy.is_some(), &uri)
            {
                return Err(self.failure(Reason::Proxy, None).into());
            }
        }
        if self.budget().expired() {
            return Err(self.failure(Reason::DeadlineExceeded, None).into());
        }
        Ok(())
    }
    pub(crate) fn send<T: Reply>(
        &self,
        ep: &Endpoint,
        mut prepared: Prepared,
        codec: Read<T>,
    ) -> Result<(T, crate::ReplyMetadata), RequestError> {
        self.spec.admit(&prepared.url, ep.publisher)?;
        if self.single_attempt {
            if let Some(error) = self
                .report
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .failures
                .first()
            {
                return Err((*error).into());
            }
            prepared.idempotent = false;
        }
        prepared.accept = ep.accept;
        prepared.identity_encoding = ep.identity_encoding;
        prepared.double_gzip = ep.double_gzip;
        prepared.stall_limit = ep.stall_limit.filter(|_| prepared.idempotent);
        prepared.wait_throttle = ep.wait_throttle && prepared.idempotent;
        prepared.throttle_retry = ep.throttle_retry.filter(|_| !self.single_attempt);
        prepared.refusals = ep.refusals;
        prepared.turn_within = ep.turn_within;
        prepared.no_content = ep.no_content;
        prepared.exact_count = ep.exact_count;
        if ep.exact_count {
            use sha2::Digest;
            let mut hash = sha2::Sha256::new();
            hash.update(b"Prefer:count=exact\0");
            hash.update(prepared.identity);
            prepared.identity = hash.finalize().into();
        }
        prepared.identity = self.licensed_identity(prepared.identity);
        prepared.publisher = ep.publisher;
        let mut codec = codec.octet_stream(ep.octet_stream);
        if let Some(limit) = ep.byte_limit {
            if limit == 0 || limit == u64::MAX {
                return Err(InputError::BodyLimit.into());
            }
            codec.limit = Some(codec.limit.map_or(limit, |old| old.min(limit)));
        }
        codec.json_rejections = ep.json_rejections && codec.name() == "application/json";
        codec.json_server_rejections =
            ep.json_server_rejections && codec.name() == "application/json";
        codec.json_absence = ep.json_absence && codec.name() == "application/json";
        codec.json_see_other = ep.json_see_other && codec.name() == "application/json";
        let (reply, origin, fetched, content_range, pagination, stale) =
            self.cached(ep, &prepared, &codec, |leg| leg.ask(&prepared, &codec))?;
        let metadata = crate::ReplyMetadata {
            identity: prepared.identity,
            origin,
            fetched,
            content_range,
            pagination,
            stale,
        };
        self.report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .replies
            .push(metadata.clone());
        Ok((reply, metadata))
    }

    /// Wait for this source's pacing, at most `within`, and say when only that wait ran out.
    fn turn(&self, within: Option<Duration>) -> Result<crate::quota::Permit<'_>, SourceError> {
        let budget = self.budget();
        let short = within.filter(|wait| *wait < budget.remaining());
        let turn = short.map_or(budget, |wait| budget.child(wait));
        self.acquire_quota_by(turn)
            .map_err(|delay| self.quota_failure(delay))?
            .ok_or_else(|| {
                // Pacing also gives up early when a turn can't come in time, so time left in the
                // budget alone doesn't make it the short wait that ran out.
                let reason = if short.is_some() && !budget.expired() {
                    Reason::LocalQuota
                } else {
                    Reason::DeadlineExceeded
                };
                self.failure(reason, None)
            })
    }

    /// Send the request. A source that declares its refusals is asked once more, after a short wait
    /// at most; when the time or the turn ends first, the refusal is still the answer.
    fn ask<T: Reply>(
        &self,
        prepared: &Prepared,
        codec: &Read<T>,
    ) -> Result<Decoded<T>, RequestError> {
        let reply = self.attempts(prepared, codec);
        let Err(RequestError::Source(refusal)) = reply else {
            return reply;
        };
        let pause = refusal
            .retry_after
            .unwrap_or_default()
            .max(crate::retry::REFUSED_PAUSE);
        if prepared.refusals.is_empty()
            || !matches!(refusal.reason, Reason::Unavailable | Reason::RateLimited)
            || pause > crate::retry::REFUSED_LIMIT
            || pause >= self.remaining()
            || !crate::retry::wait(pause, self.budget())
        {
            return Err(refusal.into());
        }
        self.attempts(prepared, codec).map_err(|error| match error {
            RequestError::Source(again)
                if matches!(again.reason, Reason::DeadlineExceeded | Reason::LocalQuota) =>
            {
                refusal.into()
            }
            _ => error,
        })
    }

    fn attempts<T: Reply>(
        &self,
        prepared: &Prepared,
        codec: &Read<T>,
    ) -> Result<Decoded<T>, RequestError> {
        // Waits a throttle reply asks for do not count as attempts on a `wait_throttle` endpoint;
        // the budget bounds them.
        let mut attempt = 0;
        // A `throttle_retry` request sent once more keeps its admission: the source refused it unread.
        let mut held = None;
        while attempt < crate::retry::ATTEMPTS {
            let permit = match held.take() {
                Some(permit) => permit,
                None => self.turn(prepared.turn_within)?,
            };
            let started = Instant::now();
            let limit = prepared.stall_limit.filter(|_| attempt == 0);
            let exchange = self.exchange(prepared, codec, limit);
            self.observe_exchange::<T>(prepared, &exchange, started.elapsed(), codec);
            if limit.is_some() && timed_out(&exchange) && !self.budget().expired() {
                attempt += 1;
                continue;
            }
            let (mut error, retryable, delay) = match exchange {
                Ok(mut response) => {
                    prepared.fill(&mut response);
                    let status = response.status;
                    if (200..300).contains(&status) || codec.decodes_error_status(status) {
                        return self.decode(response, codec).map_err(Into::into);
                    }
                    if codec.decodes_server_rejection(status)
                        && let Some(decoded) = self.decode_server_rejection(&response, codec)
                    {
                        return Ok(decoded);
                    }
                    let delay = response
                        .retry_after
                        .or(prepared.throttle_retry.filter(|_| status == 429));
                    let reason = if prepared.refusals.contains(&status) {
                        Reason::Unavailable
                    } else {
                        crate::retry::status_reason(status)
                    };
                    (
                        self.failure(reason, Some(status)),
                        crate::retry::retry_status(status),
                        delay,
                    )
                }
                Err(Failure::Local(error)) => return Err(error),
                Err(Failure::Transport(error)) => {
                    let retryable = crate::retry::retry_error(&error);
                    let reason = crate::tls::reason(&error);
                    let mut failure = self.failure(reason, None);
                    failure.tls_cause = crate::tls::cause(&error);
                    (failure, retryable, None)
                }
            };
            let once_more =
                prepared.throttle_retry.is_some() && error.status == Some(429) && attempt == 0;
            held = once_more.then_some(permit);
            let retries = prepared.idempotent || once_more;
            if self.budget().expired() {
                return Err(self.failure(Reason::DeadlineExceeded, error.status).into());
            }
            error.retry_after = delay;
            if retries && retryable && delay.is_some_and(|wait| wait >= self.budget().remaining()) {
                error.reason = Reason::RateLimited;
                return Err(error.into());
            }
            let throttled = prepared.wait_throttle && error.status == Some(429) && delay.is_some();
            if !retries || !retryable || (!throttled && attempt + 1 == crate::retry::ATTEMPTS) {
                return Err(error.into());
            }
            // A zero or past retry time still waits the ordinary backoff, so no refusal is hammered.
            let wait = delay
                .unwrap_or_default()
                .max(crate::retry::backoff(&prepared.identity, attempt));
            if !crate::retry::wait(wait, self.budget()) {
                return Err(self.failure(Reason::DeadlineExceeded, error.status).into());
            }
            if !throttled {
                attempt += 1;
            }
        }
        // Every iteration either returns or advances to the next attempt.
        Err(self.failure(Reason::Unavailable, None).into())
    }

    pub(crate) fn observe_exchange<T: Reply>(
        &self,
        prepared: &Prepared,
        exchange: &Result<Wire, Failure>,
        elapsed: Duration,
        codec: &Read<T>,
    ) {
        let (status, body, media) = match exchange {
            Ok(response) => (
                Some(response.status),
                response.body.as_slice(),
                response.content_type.as_str(),
            ),
            Err(Failure::Local(RequestError::Source(error))) => (error.status, &[][..], ""),
            Err(_) => (None, &[][..], ""),
        };
        if self.fetch.config.observations.is_some() {
            self.observed(
                &prepared.identity,
                status,
                body.len() as u64,
                crate::Shape::inspect(body, media),
                elapsed,
                (
                    std::any::type_name::<T>(),
                    false,
                    &prepared.url,
                    codec.provenance(prepared, body, status),
                    match exchange {
                        Err(Failure::Transport(error)) => crate::tls::cause(error),
                        Err(Failure::Local(RequestError::Source(error))) => error.tls_cause,
                        _ => None,
                    },
                ),
            );
        }
    }

    pub(crate) fn exchange<T: Reply>(
        &self,
        prepared: &Prepared,
        codec: &Read<T>,
        limit: Option<Duration>,
    ) -> Result<Wire, Failure> {
        let local = |error| Failure::Local(RequestError::Recording(error));
        if let Some(wire) = self.replay_exchange(prepared, codec, limit)? {
            return Ok(wire);
        }
        let started = Instant::now();
        let accept = prepared.accept.unwrap_or(codec.name());
        let mut response = if prepared.publisher {
            self.publisher_call(&prepared.url, accept)?
        } else {
            let max_body = codec.limit.unwrap_or(self.fetch.config.max_body);
            match limit {
                Some(limit) => self.hedged_call(prepared, accept, limit, max_body),
                None => self.wire_call(prepared, accept, &[]),
            }
            .map_err(Failure::Transport)?
        };
        let status = response.status().as_u16();
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_owned();
        let content_range = response
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let pagination = self.pagination_headers(prepared, &response, status)?;
        let retry_after = response
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| crate::retry::retry_after(v, std::time::SystemTime::now()));
        let fetched = crate::cache::timestamp();
        let recording = matches!(self.fetch.mode, crate::Mode::Record { .. });
        let body = self.wire_body(prepared, codec, &mut response, status, recording)?;
        let mut wire = Wire {
            fetched,
            status,
            content_type,
            content_range,
            pagination,
            body,
            retry_after,
        };
        if let Err(error) = self.contain_reply(prepared, &wire, &wire.body, status) {
            // A 429 from any source may name the key it throttled, as NCBI's body does. A keyed
            // request reads the throttle body only to scan it for its key; the reply is retried
            // and its body is never parsed, so it keeps its status and loses its body. A key
            // left in its headers, or in any other reply, is refused.
            if status != 429 {
                return Err(Failure::Local(error));
            }
            wire.body.clear();
            self.contain_response(prepared, &wire, &wire.body, status)
                .map_err(Failure::Local)?;
        }
        self.filter_wire(&mut wire, codec)?;
        if recording {
            self.record_wire(prepared, codec, &wire, started)
                .map_err(local)?;
        }
        Ok(wire)
    }
    fn replay_exchange<T: Reply>(
        &self,
        prepared: &Prepared,
        codec: &Read<T>,
        limit: Option<Duration>,
    ) -> Result<Option<Wire>, Failure> {
        let Some(exchange) = self
            .fetch
            .recordings
            .replay(
                self.spec.source,
                &prepared.identity,
                &prepared.url,
                prepared.recording(),
                codec.limit.unwrap_or(self.fetch.config.max_body),
                codec.set_part,
            )
            .map_err(|error| {
                if codec.limit.is_some() && error == crate::RecordError::Limit {
                    Failure::Local(self.failure(codec.overflow_reason, None).into())
                } else {
                    Failure::Local(RequestError::Recording(error))
                }
            })?
        else {
            return Ok(None);
        };
        let mut wire = self.replayed_wire(prepared, exchange, limit)?;
        self.filter_wire(&mut wire, codec)?;
        Ok(Some(wire))
    }
    fn filter_wire<T: Reply>(&self, wire: &mut Wire, codec: &Read<T>) -> Result<(), Failure> {
        if (200..300).contains(&wire.status)
            && let std::borrow::Cow::Owned(body) =
                codec.filtered_body(&wire.body).map_err(|_| {
                    Failure::Local(self.failure(Reason::BadReply, Some(wire.status)).into())
                })?
        {
            wire.body = body;
        }
        Ok(())
    }
    fn wire_body<T: Reply>(
        &self,
        prepared: &Prepared,
        codec: &Read<T>,
        response: &mut ureq::http::Response<ureq::Body>,
        status: u16,
        recording: bool,
    ) -> Result<Vec<u8>, Failure> {
        if prepared.method == Method::Head {
            return Ok(Vec::new());
        }
        let limit = codec.limit.unwrap_or(self.fetch.config.max_body);
        if status == 200
            && let Some(record) = codec.part_length
            && !response.headers().contains_key("content-encoding")
            && let Some(length) = response.body().content_length()
        {
            record(length);
            if length > limit {
                return Err(Failure::Local(
                    self.failure(codec.overflow_reason, Some(status)).into(),
                ));
            }
        }
        // A keyed reply is scanned for its key, and a recording or observation needs the bytes.
        if let Some(file) = codec.file
            && status == 200
            && !recording
            && !self.keyed()
            && prepared.outgoing.is_empty()
            && !prepared.double_gzip
            && self.fetch.config.observations.is_none()
        {
            self.save_body(response, status, limit, codec.overflow_reason, file)?;
            return Ok(Vec::new());
        }
        let body = self.read_body(
            response,
            status,
            recording
                || self.keyed()
                || !prepared.outgoing.is_empty()
                || codec.decodes_error_status(status)
                || codec.decodes_server_rejection(status),
            limit,
            codec.overflow_reason,
        )?;
        if prepared.double_gzip {
            return self.inner_gzip(body, status, limit, codec.overflow_reason);
        }
        Ok(body)
    }
    fn replayed_wire(
        &self,
        prepared: &Prepared,
        mut exchange: Exchange,
        limit: Option<Duration>,
    ) -> Result<Wire, Failure> {
        let delay = Duration::from_millis(exchange.delay_ms);
        let stalled = limit.filter(|limit| delay >= *limit);
        if !self.budget().advance(stalled.unwrap_or(delay)) {
            return Err(Failure::Local(
                self.failure(Reason::DeadlineExceeded, Some(exchange.status))
                    .into(),
            ));
        }
        if stalled.is_some() {
            return Err(Failure::Transport(ureq::Error::Timeout(
                ureq::Timeout::Global,
            )));
        }
        // Sidecars become non-serializable Bytes on read. Scan their raw body
        // separately while deriving metadata from every remaining exchange field.
        let body = std::mem::replace(&mut exchange.body, Body::Text(String::new()));
        self.contain_reply(prepared, &exchange, body.bytes(), exchange.status)
            .map_err(Failure::Local)?;
        Ok(Wire {
            fetched: exchange.fetched,
            status: exchange.status,
            content_type: exchange.content_type,
            content_range: exchange.content_range,
            pagination: exchange.pagination,
            body: body.bytes().to_vec(),
            retry_after: exchange.retry_after_ms.map(Duration::from_millis),
        })
    }
    fn record_wire<T: Reply>(
        &self,
        prepared: &Prepared,
        codec: &Read<T>,
        wire: &Wire,
        started: Instant,
    ) -> Result<(), crate::RecordError> {
        let exchange = Exchange {
            rpc: None,
            fetched: wire.fetched,
            status: wire.status,
            content_type: wire.content_type.clone(),
            content_range: wire.content_range.clone(),
            pagination: wire.pagination.clone(),
            body: if codec.binary() {
                Body::Bytes(wire.body.clone())
            } else {
                Body::capture(wire.body.clone())?
            },
            delay_ms: crate::record::millis(started.elapsed())?,
            retry_after_ms: wire.retry_after.map(crate::record::millis).transpose()?,
        };
        self.fetch.recordings.append(
            self.spec.source,
            &prepared.identity,
            &prepared.url,
            prepared.recording(),
            exchange,
            codec.set_part,
        )
    }

    fn decode_server_rejection<T: Reply>(
        &self,
        response: &Wire,
        codec: &Read<T>,
    ) -> Option<Decoded<T>> {
        if !codec.accepts(&response.content_type)
            || self.budget().expired()
            || codec.validate(&response.body).is_err()
        {
            return None;
        }
        let body = codec.normalized_body(&response.content_type, &response.body);
        if body.len() as u64 > codec.limit.unwrap_or(self.fetch.config.max_body) {
            return None;
        }
        let reply =
            codec.decode_response(&body, response.content_range.as_deref(), response.status)?;
        if self.budget().expired() {
            return None;
        }
        Some(Decoded {
            reply,
            status: response.status,
            body: body.into_owned(),
            fetched: response.fetched,
            content_range: response.content_range.clone(),
            pagination: response.pagination.clone(),
        })
    }

    fn decode<T: Reply>(&self, response: Wire, codec: &Read<T>) -> Result<Decoded<T>, SourceError> {
        let status = response.status;
        let bad = || self.failure(Reason::BadReply, Some(status));
        if !codec.accepts(&response.content_type) {
            return Err(bad());
        }
        if self.budget().expired() {
            return Err(self.failure(Reason::DeadlineExceeded, Some(status)));
        }
        codec
            .validate(&response.body)
            .map_err(|reason| self.failure(reason, Some(status)))?;
        let body = codec.normalized_body(&response.content_type, &response.body);
        if body.len() as u64 > codec.limit.unwrap_or(self.fetch.config.max_body) {
            return Err(self.failure(codec.overflow_reason, Some(status)));
        }
        let reply = codec
            .decode_response(&body, response.content_range.as_deref(), status)
            .ok_or_else(bad)?;
        if self.budget().expired() {
            return Err(self.failure(Reason::DeadlineExceeded, Some(status)));
        }
        let body = match body {
            std::borrow::Cow::Borrowed(_) => response.body,
            std::borrow::Cow::Owned(body) => body,
        };
        Ok(Decoded {
            reply,
            status,
            body,
            fetched: response.fetched,
            content_range: response.content_range,
            pagination: response.pagination,
        })
    }
}

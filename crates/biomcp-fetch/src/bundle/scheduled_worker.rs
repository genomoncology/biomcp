//! Keep scheduled bundle work within the transport worker boundary.
use super::{BundleInfo, ScheduledBundle};
use crate::{Cancellation, Fetch, RequestError};
use serde_json::json;
use std::{
    io::{self, Write},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

/// Used when the asked wait does not fit the clock.
const LONGEST_WAIT: Duration = Duration::from_secs(365 * 24 * 60 * 60);

/// Owns the background work until the server shuts down.
#[derive(Debug)]
pub struct ScheduledRefresh {
    cancel: Cancellation,
    worker: Option<JoinHandle<()>>,
}

impl ScheduledRefresh {
    /// Refresh the allowed stored bundles using the server's shared store and quotas.
    pub fn start(
        fetch: &Fetch,
        bundles: impl Iterator<Item = &'static dyn ScheduledBundle>,
        interval: Option<Duration>,
    ) -> io::Result<Self> {
        let (fetch, cancel) = fetch.cancellable().map_err(io::Error::other)?;
        let stop = cancel.clone();
        // A server that keeps restarting must not keep downloading (1664).
        let delay = fetch.config.hosted_bundle_start_delay_seconds.get();
        let first = Instant::now() + Duration::from_secs(delay.into());
        let schedule: Vec<_> = bundles
            .filter(|bundle| {
                let (spec, name, fresh) = bundle.declaration();
                if fetch.disabled(spec.source) {
                    return false;
                }
                // A zero period would make the loop refresh without waiting, even under an override.
                let periodic = fresh.seconds().is_some_and(|seconds| seconds > 0);
                if !periodic {
                    log(json!({"event":"hosted_bundle_refresh","outcome":"skipped",
                        "source":spec.source,"bundle":name,"reason":"no-refresh-period"}));
                }
                periodic
            })
            .map(|bundle| (first, bundle))
            .collect();
        let worker = (!schedule.is_empty())
            .then(|| {
                thread::Builder::new()
                    .name("hosted-bundle-refresh".into())
                    .spawn(move || run(&fetch, &stop, interval, schedule))
            })
            .transpose()?;
        Ok(Self { cancel, worker })
    }
}

impl Drop for ScheduledRefresh {
    fn drop(&mut self) {
        self.cancel.cancel();
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            if worker.join().is_err() {
                log(
                    json!({"event":"hosted_bundle_refresh","outcome":"failed","reason":"worker-stopped"}),
                );
            }
        }
    }
}

fn run(
    fetch: &Fetch,
    stop: &Cancellation,
    interval: Option<Duration>,
    mut schedule: Vec<(Instant, &'static dyn ScheduledBundle)>,
) {
    if let Some(cache) = &fetch.cache
        && cache
            .remove_abandoned_parts(crate::cache::OPEN_WAIT)
            .is_err()
    {
        log(json!({"event":"hosted_bundle_refresh","outcome":"failed","reason":"local-error"}));
    }
    while !stop.is_cancelled() {
        let Some((due, bundle)) = schedule.iter_mut().min_by_key(|(due, _)| *due) else {
            break;
        };
        let wait = due.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            thread::park_timeout(wait);
            continue;
        }
        let (delay, result) = bundle.refresh_if_due(fetch, interval);
        // A source can ask for a wait too long for the clock, which must not stop the others (1664).
        let now = Instant::now();
        *due = now.checked_add(delay).unwrap_or(now + LONGEST_WAIT);
        if !stop.is_cancelled() {
            let (spec, name, _) = bundle.declaration();
            report(spec.source, name, result);
        }
    }
}

fn report(
    source: biomcp_types::Source,
    bundle: &str,
    result: Result<Option<BundleInfo>, RequestError>,
) {
    let (outcome, reason, status) = match result {
        Ok(None) => return,
        Ok(Some(_)) => ("published", serde_json::Value::Null, None),
        Err(RequestError::Source(error)) => ("failed", json!(error.reason), error.status),
        Err(_) => ("failed", json!("local-error"), None),
    };
    log(json!({
        "event": "hosted_bundle_refresh",
        "outcome": outcome,
        "source": source,
        "bundle": bundle,
        "reason": reason,
        "http_status": status,
    }));
}

fn log(event: serde_json::Value) {
    // Diagnostics cannot interfere with serving or replacing a bundle.
    let _ = writeln!(io::stderr().lock(), "{event}");
}

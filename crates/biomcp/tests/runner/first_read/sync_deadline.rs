//! A stopped bundle transfer keeps the publisher's cause and can reuse a completed file.
use super::{Check, GENCC_VALIDITY, Stub, bodies, configured, invoke, words};
use crate::runner::transcript;
use libtest_mimic::Trial;
use serde_json::{Value, json};

const SYNC: &[&str] = &["sync", "orphadata"];
const AGES: &str = "en_product9_ages.xml";
const PREVALENCE: &str = "en_product9_prev.xml";

pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript::trial(
            "disease-orphadata/sync-deadline-retains-completed-download",
            || retain_completed().map_err(Into::into),
        ),
        transcript::trial(
            "disease-orphadata/sync-deadline-refetches-expired-download",
            || refetch_expired().map_err(Into::into),
        ),
        transcript::trial(
            "disease-gene-validity/first-read-keeps-download-failure",
            || keep_failure().map_err(Into::into),
        ),
    ]
}

/// Stop the first sync while the ages file is held, after the prevalence file completed.
fn stopped_sync() -> Result<(super::Environment, Stub, Value), String> {
    let recorded = bodies("disease/orphadata-synthetic/orphadata")?;
    let mut held = false;
    let stub = Stub::for_source_with_held_response(
        "www.orphadata.com",
        "application/xml",
        move |request| {
            if request.contains(AGES) && !held {
                held = true;
                return Ok(None);
            }
            recorded
                .iter()
                .find(|(path, _)| request.contains(path))
                .map(|(_, body)| Some(body.clone()))
                .ok_or_else(|| format!("unexpected Orphadata request: {request}"))
        },
    )?;
    let (env, stub) = configured(stub, json!({"sync_timeout_seconds":15}))?;
    let failed = invoke(&env, words(SYNC), 4)?;
    Ok((env, stub, failed))
}

fn requests_for(requests: &[(String, String)], file: &str) -> usize {
    requests
        .iter()
        .filter(|(_, request)| request.contains(file))
        .count()
}

fn retain_completed() -> Check {
    let (env, stub, failed) = stopped_sync()?;
    let again = invoke(&env, words(SYNC), 0)?;
    let requests = stub.finish()?;
    if failed.pointer("/sources/0/reason") != Some(&json!("deadline-exceeded"))
        || failed.pointer("/next/0/args") != Some(&json!(SYNC))
        || failed.get("result").is_some()
        || again.get("status") != Some(&json!("complete"))
        || requests_for(&requests, PREVALENCE) != 1
        || requests_for(&requests, AGES) != 2
    {
        return Err(format!(
            "expected the retry to fetch the ages file only: {failed}; {again}; {requests:?}"
        ));
    }
    Ok(())
}

/// A kept file older than the bundle's freshness window is fetched again, not published as new.
fn refetch_expired() -> Check {
    let (env, stub, failed) = stopped_sync()?;
    let past = std::time::SystemTime::now() - std::time::Duration::from_secs(31 * 86_400);
    let mut kept = 0;
    for path in transfer_files(env.root())? {
        std::fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(past))
            .map_err(|e| e.to_string())?;
        kept += 1;
    }
    let again = invoke(&env, words(SYNC), 0)?;
    let requests = stub.finish()?;
    if kept == 0
        || failed.pointer("/sources/0/reason") != Some(&json!("deadline-exceeded"))
        || again.get("status") != Some(&json!("complete"))
        || requests_for(&requests, PREVALENCE) != 2
    {
        return Err(format!(
            "expected the retry to fetch the expired prevalence file again ({kept} kept): \
             {failed}; {again}; {requests:?}"
        ));
    }
    Ok(())
}

fn transfer_files(root: &std::path::Path) -> Result<Vec<std::path::PathBuf>, String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(root).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            found.extend(transfer_files(&path)?);
        } else if path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(".tmp"))
        {
            found.push(path);
        }
    }
    Ok(found)
}

fn keep_failure() -> Check {
    let stub = Stub::with_length(
        "thegencc.org",
        |_| "text/csv",
        |_| Ok("truncated".into()),
        |_, bytes| bytes + 10,
    )?;
    let (env, stub) = configured(stub, json!({"disable_sources":["ols"]}))?;
    let read = words(GENCC_VALIDITY);
    let first = invoke(&env, read.clone(), 4)?;
    let again = invoke(&env, read, 4)?;
    let requests = stub.finish()?;
    if requests.len() != 1
        || [&first, &again].into_iter().any(|reply: &Value| {
            reply.pointer("/sources/0/state") != Some(&json!("failed"))
                || reply.pointer("/sources/0/reason") != Some(&json!("bad-reply"))
                || reply.get("local_error").is_some()
        })
    {
        return Err(format!(
            "the first-read backoff lost the download failure: {first}; {again}; {requests:?}"
        ));
    }
    Ok(())
}

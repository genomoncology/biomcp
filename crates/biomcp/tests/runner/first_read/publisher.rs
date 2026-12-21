//! Feature disease-gene-validity: distinguish publisher backoff from local bundle state.
use super::super::{
    bundle_pinned::hosted,
    bundle_sync::database,
    configuration::invoke,
    mcp::{exchange, request},
    network_stub::Stub,
};
use super::{Check, GENCC_DISEASE_TITLE, GENCC_VALIDITY, configured, live, words};
use libtest_mimic::Trial;
use serde_json::{Value, json};

pub(super) fn trials() -> Vec<Trial> {
    vec![
        super::super::transcript::trial("disease-gene-validity/cold-publisher-backoff", || {
            cold().map_err(Into::into)
        }),
        super::super::transcript::trial("disease-gene-validity/publisher-retry-expiry", || {
            retry_expiry().map_err(Into::into)
        }),
        super::super::transcript::trial("disease-gene-validity/serve-stale-gencc", || {
            stale().map_err(Into::into)
        }),
    ]
}

pub(super) fn retry_peer(host: &str) -> Result<Stub, String> {
    Stub::with_headers(
        &[host],
        |_| "text/html",
        |_| Ok(String::new()),
        |_, bytes| bytes,
        |_| 429,
        |_| "Retry-After: 300\r\n".to_owned(),
    )
}

fn cold() -> Check {
    let (env, stub) = configured(
        retry_peer("thegencc.org")?,
        json!({"disable_sources":["ols"]}),
    )?;
    let first = invoke(&env, words(GENCC_VALIDITY), 4)?;
    let repeated = invoke(&env, words(GENCC_VALIDITY), 4)?;
    for reply in [&first, &repeated] {
        assert_backoff(reply, 300)?;
    }
    // Advance the persisted countdowns by a minute. The default local wait has now expired.
    database(&env)?
        .execute(
            "UPDATE bundle_first_read SET until=until-61,publisher_until=publisher_until-61
             WHERE name='gencc-submissions'",
            [],
        )
        .map_err(|e| e.to_string())?;
    let reopened = invoke(&env, words(GENCC_VALIDITY), 4)?;
    let mut server = hosted(&env)?;
    let frame = request(
        json!("hosted"),
        "tools/call",
        json!({"name":"biomcp","arguments":{"args":GENCC_VALIDITY}}),
    );
    let result = server.request_with_headers(
        "POST",
        "/mcp",
        &frame.to_string(),
        "x-biomcp-use: academic\r\n",
    );
    server.stop()?;
    let (_, hosted) = result?;
    let served = hosted
        .pointer("/result/structuredContent")
        .ok_or_else(|| format!("missing hosted reply: {hosted}"))?;

    for reply in [&reopened, served] {
        assert_backoff(reply, 239)?;
    }
    let requests = stub.finish()?;
    if requests.len() != 1 {
        return Err(format!(
            "expected one publisher request across four reads: {requests:?}"
        ));
    }
    Ok(())
}

pub(super) fn assert_backoff(reply: &Value, max_delay: u64) -> Check {
    let guidance = reply
        .pointer("/sources/0/notices")
        .and_then(Value::as_array);
    let retry = guidance.into_iter().flatten().any(|notice| {
        notice
            .get("retry_after_seconds")
            .and_then(Value::as_u64)
            .is_some_and(|delay| (max_delay - 60..=max_delay).contains(&delay))
            && notice
                .get("message")
                .and_then(Value::as_str)
                .is_some_and(|message| message.contains("retry"))
    });
    let has_sync = reply
        .get("next")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|step| step.get("kind") == Some(&json!("sync")));
    if reply.pointer("/sources/0/state") != Some(&json!("failed"))
        || reply.pointer("/sources/0/reason") != Some(&json!("rate-limited"))
        || !retry
        || has_sync
    {
        return Err(format!(
            "expected publisher backoff and retry guidance: {reply}"
        ));
    }
    Ok(())
}

fn retry_expiry() -> Check {
    let mut first = true;
    let stub = Stub::with_headers(
        &["thegencc.org"],
        |_| "text/html",
        |_| Ok(String::new()),
        |_, bytes| bytes,
        |_| 429,
        move |_| {
            if std::mem::take(&mut first) {
                "Retry-After: 300\r\n".to_owned()
            } else {
                String::new()
            }
        },
    )?;
    let (env, stub) = configured(
        stub,
        json!({"mcp_tool_mode":"typed","auto_sync_retry_seconds":300,"disable_sources":["ols"]}),
    )?;
    check_wait(&env)?;
    // Expire the saved publisher and local admission waits without sleeping.
    let changed = database(&env)?
        .execute(
            "UPDATE bundle_first_read SET until=0,publisher_until=0 WHERE name='gencc-submissions'",
            [],
        )
        .map_err(|e| e.to_string())?;
    if changed != 1 {
        return Err(format!(
            "expected one saved publisher wait, changed {changed} rows"
        ));
    }
    // The publisher refuses again without a Retry-After. BioMCP's own backoff now holds the
    // next read, so the reply names that wait and offers no step that BioMCP would refuse.
    check_wait(&env)?;
    let requests = stub.finish()?;
    if requests.len() != 4 {
        return Err(format!(
            "expected the initial refusal and three attempts after expiry: {requests:?}"
        ));
    }
    Ok(())
}

/// Both surfaces name the running wait and offer no immediate retry.
fn check_wait(env: &super::Environment) -> Check {
    let cli = invoke(env, words(GENCC_VALIDITY), 4)?;
    let call = super::super::protocol::typed_catalog::entity(
        "get_disease",
        json!({"id":GENCC_DISEASE_TITLE,"section":"gene-validity","source":"gencc"}),
    );
    let replies = exchange(env, &[request(json!(1), "tools/call", call)])?;
    let typed = replies
        .iter()
        .find(|reply| reply["id"] == 1)
        .and_then(|reply| reply.pointer("/result/structuredContent"))
        .ok_or_else(|| format!("missing typed reply: {replies:?}"))?;
    for reply in [&cli, typed] {
        assert_backoff(reply, 300)?;
        let offered = reply["next"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|step| matches!(step["kind"].as_str(), Some("fresh" | "restart")));
        if offered {
            return Err(format!("offered a retry during the wait: {reply}"));
        }
    }
    Ok(())
}

fn stale() -> Check {
    let (env, stub) = live(
        "thegencc.org",
        "disease/gene-validity/gencc",
        json!({"disable_sources":["ols"]}),
    )?;
    invoke(&env, words(GENCC_VALIDITY), 0)?;
    database(&env)?
        .execute(
            "UPDATE bundle SET fresh_until=0 WHERE name='gencc-submissions'",
            [],
        )
        .map_err(|e| e.to_string())?;
    let reply = invoke(&env, words(GENCC_VALIDITY), 0)?;
    let requests = stub.finish()?;
    if reply.get("status") != Some(&json!("partial"))
        || reply.pointer("/sources/0/state") != Some(&json!("stale"))
        || !reply
            .to_string()
            .contains("OLS could not check MONDO descendants (disabled).")
        || reply.pointer("/page/returned") != Some(&json!(2))
        || requests.len() != 1
    {
        return Err(format!(
            "expected stored GenCC rows marked stale: {reply}; {requests:?}"
        ));
    }
    Ok(())
}

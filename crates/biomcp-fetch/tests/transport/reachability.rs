use super::*;

pub(super) fn check() -> Result<(), Box<dyn std::error::Error>> {
    let stub = Stub::new(200, "text/plain", "reachable", None);
    let wait = machine_wait(Duration::from_secs(2));
    let spec = stub.spec(KeyUse::None, wait);
    let fetch = fetch();
    let leg = fetch.leg(spec, fetch.deadline(wait));
    leg.probe(&spec.get("/probe"), biomcp_fetch::Input::Params(&[]))?;
    leg.probe(
        &spec.post_json("/probe").idempotent(),
        biomcp_fetch::Input::json(&[], &serde_json::json!({"query":"health"})),
    )?;
    let error = leg
        .probe(&spec.get("/probe").bytes(3), Input::Params(&[]))
        .err();
    assert!(
        matches!(error, Some(biomcp_fetch::RequestError::Source(e)) if e.reason == Reason::TooLarge),
        "an oversized probe reply must be refused as too large"
    );
    assert_eq!(
        stub.finish().len(),
        3,
        "each probe must reach the stub once"
    );
    let stub = Stub::new(200, "application/json", "sensitive", None);
    let spec = stub.spec(
        KeyUse::Required(credential(KeyPlace::Bearer)),
        machine_wait(Duration::from_secs(2)),
    );
    let fetch = Fetch::open(FetchConfig {
        disabled_sources: [spec.source].into(),
        ..Default::default()
    })?;
    let leg = fetch.leg(spec, fetch.deadline(machine_wait(Duration::from_secs(2))));
    let error = leg
        .probe(&spec.get("/probe"), biomcp_fetch::Input::Params(&[]))
        .err();
    assert!(
        matches!(error, Some(biomcp_fetch::RequestError::Source(e)) if e.reason == Reason::Disabled),
        "a disabled source must refuse the probe"
    );
    assert!(
        stub.finish().is_empty(),
        "a disabled source must send no request"
    );
    Ok(())
}

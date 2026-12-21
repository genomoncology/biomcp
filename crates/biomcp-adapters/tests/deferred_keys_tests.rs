//! Source admission resolves only the required credential.
use biomcp_fetch::{Fetch, FetchConfig, Mode};
use biomcp_test_support::wait::machine_wait;
use std::sync::mpsc;
#[test]
fn alphagenome_resolves_only_its_own_key_at_source_admission() {
    let (sent, received) = mpsc::channel();
    let mut secrets = biomcp_fetch::Secrets::default();
    secrets.defer(biomcp_fetch::SecretName::AlphaGenomeApiKey, move || {
        sent.send(()).unwrap();
        Ok(Some(biomcp_fetch::Secret::new("synthetic-alphagenome-key")))
    });
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Offline,
        secrets,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(received.try_iter().count(), 0);
    let source = &biomcp_adapters::alphagenome::SPEC;
    let leg = fetch.leg(
        source,
        fetch.deadline(machine_wait(std::time::Duration::from_secs(1))),
    );
    let request = biomcp_adapters::alphagenome::ScoreRequest::human_legacy(
        biodata::Build::GRCh38,
        "7".parse().unwrap(),
        140753336,
        "A",
        "T",
    )
    .unwrap();
    for _ in 0..2 {
        let result = biomcp_adapters::alphagenome::score(&leg, &request);
        assert!(
            matches!(result, Err(biomcp_fetch::RequestError::Source(error))
            if error.reason == biomcp_types::Reason::Offline)
        );
    }
    assert_eq!(received.try_iter().count(), 1);
}

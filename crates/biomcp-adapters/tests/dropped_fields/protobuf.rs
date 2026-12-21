//! Project AlphaGenome's recorded metadata response through the public key check.
use super::{Check, verify};
use biomcp_adapters::key_check;
use biomcp_fetch::{Fetch, FetchConfig, Mode, Secret, SecretName, Secrets};
use biomcp_test_support::wait::machine_wait;
use biomcp_types::KeyCheckStatus;
use prost::encoding::{DecodeContext, decode_key, skip_field};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    ops::Range,
    path::Path,
    time::Duration,
};

const RECORDING: &str = "08c450db069dc4141efb1d9f6f4eaaf0392a927460b3dee796fd2e3f618d06ec.json";
const CAPTURE: &str = "../../../../tests/replies/key-check/working/alphagenome/";

fn fields(mut bytes: &[u8]) -> Check<BTreeMap<u32, Vec<Range<usize>>>> {
    let mut found = BTreeMap::<_, Vec<_>>::new();
    let size = bytes.len();
    while !bytes.is_empty() {
        let start = size - bytes.len();
        let (tag, kind) = decode_key(&mut bytes)?;
        skip_field(kind, tag, &mut bytes, DecodeContext::default())?;
        found
            .entry(tag)
            .or_default()
            .push(start..size - bytes.len());
    }
    Ok(found)
}

#[expect(
    clippy::disallowed_methods,
    reason = "Replace the metadata message only inside the isolated RPC recording"
)]
fn accepts(dir: &Path, file: &Path, bytes: &[u8]) -> Check<bool> {
    fs::write(file, bytes)?;
    let mut secrets = Secrets::default();
    secrets.insert(
        SecretName::AlphaGenomeApiKey,
        Secret::new("synthetic-replay-key"),
    );
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay {
            dir: dir.to_owned(),
        },
        secrets,
        ..Default::default()
    })?;
    Ok(matches!(
        key_check::run(
            &fetch,
            SecretName::AlphaGenomeApiKey,
            machine_wait(Duration::from_secs(30))
        ),
        KeyCheckStatus::Working
    ))
}

#[expect(
    clippy::disallowed_methods,
    reason = "Copy the retained RPC recording and read its message fixture"
)]
pub(super) fn alphagenome() -> Check {
    let origin = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/dropped_fields")
        .join(CAPTURE);
    let body = fs::read(origin.join("metadata.bin"))?;
    let temp = tempfile::tempdir()?;
    let source = temp.path().join("alphagenome");
    fs::create_dir(&source)?;
    fs::copy(origin.join(RECORDING), source.join(RECORDING))?;
    let file = source.join("metadata.bin");
    if !accepts(temp.path(), &file, &body)? {
        return Err("AlphaGenome metadata baseline replay failed".into());
    }
    let mut dropped = BTreeSet::new();
    for (tag, ranges) in fields(&body)? {
        let mut candidate = body.clone();
        for range in ranges.into_iter().rev() {
            candidate.drain(range);
        }
        if accepts(temp.path(), &file, &candidate)? {
            dropped.insert(format!("/{tag}"));
        }
    }
    verify(
        "AlphaGenome GetMetadata",
        include_str!("alphagenome.txt"),
        &dropped,
    )
}

//! Keep HTTP identity and response envelopes unchanged across source-body mutations.
use super::Check;
use biomcp_fetch::{Fetch, FetchConfig, KeyUse, Leg, Mode, Secret, Secrets, SourceSpec};
use biomcp_test_support::recordings::{cache_acquisition, copy_capture};
use biomcp_test_support::wait::machine_wait;
use serde_json::Value;
use std::{
    fmt::Debug,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

const BODY: &str = "/exchanges/0/body/value";
const KIND: &str = "/exchanges/0/body/kind";

pub(super) struct Replay {
    _temp: tempfile::TempDir,
    dir: PathBuf,
    output: PathBuf,
    record: Value,
    spec: &'static SourceSpec,
}

impl Replay {
    pub(super) fn open(recording: &str, companions: bool) -> Check<Self> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/replies");
        Self::open_at(&root, recording, companions)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "Open retained captures and prepare an isolated replay directory for the adapter"
    )]
    pub(super) fn open_at(root: &Path, recording: &str, companions: bool) -> Check<Self> {
        let path = Path::new(recording);
        let file = root.join(path);
        let mut record: Value = serde_json::from_slice(&fs::read(&file)?)?;
        let exchanges = record
            .get_mut("exchanges")
            .and_then(Value::as_array_mut)
            .ok_or("recorded exchanges missing")?;
        let success = exchanges
            .iter()
            .position(|exchange| exchange.get("status").and_then(Value::as_u64) == Some(200))
            .ok_or("recording has no successful publisher reply")?;
        exchanges.drain(..success);
        let source_id = serde_json::from_value(
            record
                .get("source")
                .cloned()
                .ok_or("recorded source missing")?,
        )?;
        let spec = biomcp_adapters::decl::decl(source_id).spec;
        let temp = tempfile::tempdir()?;
        let dir = temp.path().join("replay");
        let parent = path.parent().ok_or("source directory")?;
        let source = parent.file_name().ok_or("source name")?;
        if companions {
            let capture = file
                .parent()
                .and_then(Path::parent)
                .ok_or("capture directory")?;
            copy_capture(capture, &dir, |_, record| cache_acquisition(record, 42))?;
        }
        fs::create_dir_all(dir.join(source))?;
        let output = dir
            .join(source)
            .join(path.file_name().ok_or("recording name")?);
        if record.pointer(KIND) == Some(&Value::from("sidecar")) {
            let stem = path
                .file_stem()
                .and_then(|name| name.to_str())
                .ok_or("recording stem")?;
            let sidecar = format!("{stem}-{success}.bin");
            if record.pointer(BODY).and_then(Value::as_str) != Some(sidecar.as_str()) {
                return Err("recording does not name its selected sidecar".into());
            }
            let text = fs::read_to_string(file.with_file_name(sidecar))?;
            *record.pointer_mut(KIND).ok_or("body kind")? = Value::from("text");
            *record.pointer_mut(BODY).ok_or("body missing")? = Value::from(text);
        }
        cache_acquisition(&mut record, 42);
        Ok(Self {
            _temp: temp,
            dir,
            output,
            record,
            spec,
        })
    }

    pub(super) fn with_spec(mut self, spec: &'static SourceSpec) -> Check<Self> {
        if self.spec.source != spec.source {
            return Err("recorded source does not match the request specification".into());
        }
        self.spec = spec;
        Ok(self)
    }

    pub(super) fn body(&self) -> Check<Value> {
        self.record
            .pointer(BODY)
            .cloned()
            .ok_or_else(|| "body missing".into())
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "Write each mutated body to the isolated recording before replaying it"
    )]
    pub(super) fn project<T: Debug>(
        &mut self,
        body: &Value,
        project: impl Fn(&Fetch, &Leg<'_>) -> Check<T>,
    ) -> Check<Check<String>> {
        *self.record.pointer_mut(BODY).ok_or("body missing")? = body.clone();
        fs::write(&self.output, serde_json::to_vec(&self.record)?)?;
        let mut secrets = Secrets::default();
        if let KeyUse::Required(key) = self.spec.key {
            secrets.insert(key.secret, Secret::new("synthetic-replay-key"));
        }
        let fetch = Fetch::open(FetchConfig {
            mode: Mode::Replay {
                dir: self.dir.clone(),
            },
            secrets,
            source_data_max_age_days: 1_000_000,
            ..Default::default()
        })?;
        let leg = fetch.leg(
            self.spec,
            fetch.deadline(machine_wait(Duration::from_secs(30))),
        );
        Ok(project(&fetch, &leg).map(|mapped| format!("{mapped:?}")))
    }
}

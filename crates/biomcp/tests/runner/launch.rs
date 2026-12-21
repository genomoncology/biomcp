use std::{fs, io, path::Path, sync::Arc};

use biomcp_test_support::environment as child_environment;
pub(super) use child_environment::ENV_PATHS;

#[derive(Clone, Debug)]
pub(super) struct Environment {
    root: Arc<tempfile::TempDir>,
    selected_executable: Option<std::path::PathBuf>,
    replay_owner: Option<Arc<tempfile::TempDir>>,
    transcript: Option<Arc<super::transcript::Context>>,
    product_defaults: bool,
}

impl Environment {
    pub(super) fn new() -> io::Result<Self> {
        let root = child_environment::new()?;
        Ok(Self {
            root: Arc::new(root),
            selected_executable: None,
            replay_owner: None,
            transcript: super::transcript::current(),
            product_defaults: false,
        })
    }

    /// Start servers exactly as written, so a trial sees the tools a user gets by default.
    pub(super) fn with_product_defaults(mut self) -> Self {
        self.product_defaults = true;
        self
    }

    tool_only! {
    pub(super) fn using_executable(&self, binary: &Path) -> Self {
        let mut environment = self.clone();
        environment.selected_executable = Some(executable(binary));
        environment
    }
    }

    pub(super) fn with_replay_owner(mut self, owner: Arc<tempfile::TempDir>) -> Self {
        self.replay_owner = Some(owner);
        self
    }

    pub(super) fn config(&self, value: &serde_json::Value) -> io::Result<()> {
        let directory = self.config_directory();
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("config.json"), serde_json::to_vec(value)?)
    }
    fn config_directory(&self) -> std::path::PathBuf {
        self.root.path().join("config/biomcp")
    }
    pub(super) fn typed_mcp(&self) -> io::Result<bool> {
        match fs::read(self.config_directory().join("config.json")) {
            Ok(bytes) => {
                let config: serde_json::Value = serde_json::from_slice(&bytes)?;
                Ok(config
                    .get("mcp_tool_mode")
                    .and_then(serde_json::Value::as_str)
                    == Some("typed"))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }
    /// Ask for the tool list a trial was written for. A trial that names no mode calls the single
    /// `biomcp` tool, and one that names only typed mode reads the full catalog. Trials of the
    /// product's own default opt out through `with_product_defaults`.
    fn stated_tool_list(&self, args: &[String]) -> Vec<String> {
        let mut stated = args.to_vec();
        if args.first().is_none_or(|word| word != "serve") {
            return stated;
        }
        let flag = |name: &str| {
            args.iter()
                .position(|word| word == name)
                .and_then(|index| args.get(index + 1))
        };
        let path = flag("--config").map_or_else(
            || self.config_directory().join("config.json"),
            std::path::PathBuf::from,
        );
        // A trial may plant an unreadable file; the server under test reports that itself.
        let config = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .unwrap_or_default();
        let mode = flag("--tool-mode")
            .map(String::as_str)
            .or_else(|| config.get("mcp_tool_mode").and_then(|mode| mode.as_str()));
        match mode {
            None if config.get("mcp_tool_mode").is_none()
                && !stated.contains(&"--tool-mode".into()) =>
            {
                stated.splice(1..1, ["--tool-mode".into(), "single".into()]);
            }
            Some(mode)
                if mode.eq_ignore_ascii_case("typed")
                    && flag("--catalog").is_none()
                    && config.get("mcp_catalog").is_none() =>
            {
                stated.splice(1..1, ["--catalog".into(), "full".into()]);
            }
            _ => {}
        }
        stated
    }
    /// Write a case's configuration with its publisher dataset age limit pinned.
    pub(super) fn case_config(&self, case: &super::case_data::Case) -> io::Result<()> {
        self.config(&case_config(case))
    }
    pub(super) fn globals(&self, replay: Option<&Path>, offline: bool) -> Vec<String> {
        if offline {
            vec![
                "--offline".into(),
                "--case-cache".into(),
                self.root.path().join("case-cache").to_string_lossy().into(),
            ]
        } else if let Some(replay) = replay {
            vec![
                "--replay".into(),
                replay.to_string_lossy().into(),
                "--case-cache".into(),
                self.root.path().join("case-cache").to_string_lossy().into(),
            ]
        } else {
            Vec::new()
        }
    }
    pub(super) fn shared_root(&self) -> Arc<tempfile::TempDir> {
        Arc::clone(&self.root)
    }

    pub(super) fn root(&self) -> &Path {
        self.root.path()
    }

    pub(super) fn command(
        &self,
        program: impl AsRef<Path>,
        args: &[String],
    ) -> super::capture::Capture {
        self.command_with_arguments(program, args, args)
    }

    // All case steps and launch-boundary proofs use this child-only boundary.
    #[expect(
        clippy::disallowed_methods,
        reason = "The launcher alone selects an explicitly installed artifact"
    )]
    pub(super) fn command_with_arguments(
        &self,
        program: impl AsRef<Path>,
        args: &[String],
        transcript_args: &[String],
    ) -> super::capture::Capture {
        let selected = if program.as_ref() == Path::new(env!("CARGO_BIN_EXE_biomcp")) {
            self.selected_executable
                .clone()
                .unwrap_or_else(|| executable(program.as_ref()))
        } else {
            executable(program.as_ref())
        };
        // The transcript keeps the caller's words; only the launched server gets the stated mode.
        let stated = (program.as_ref() == Path::new(env!("CARGO_BIN_EXE_biomcp"))
            && !self.product_defaults)
            .then(|| self.stated_tool_list(args));
        let args = stated.as_deref().unwrap_or(args);
        let mut command = child_environment::command(&selected, self.root.path(), args);
        let nested = std::env::current_exe().is_ok_and(|runner| runner == program.as_ref());
        if let Some(profile) = std::env::var_os("LLVM_PROFILE_FILE")
            && let Some(directory) = Path::new(&profile).parent()
        {
            // A nested test runner remains harness execution. Its own product
            // children pass through this boundary and receive binary profiles.
            let pattern = if nested {
                "harness-%m-%p.profraw"
            } else {
                "bin-%m-%p.profraw"
            };
            command.env("LLVM_PROFILE_FILE", directory.join(pattern));
        }
        if nested {
            // Nested runner proofs must retain the selection, never falling
            // back to Cargo's binary merely because a helper cleared its env.
            for key in ["BIOMCP_TEST_EXECUTABLE", "BIOMCP_TEST_FIXTURES"] {
                if let Some(value) = std::env::var_os(key) {
                    command.env(key, value);
                }
            }
        }
        super::capture::Capture::new(
            command,
            if !nested {
                self.transcript.clone()
            } else {
                None
            },
            transcript_args,
            self.root.path(),
            self.replay_owner.clone(),
        )
    }
}

pub(crate) use super::fixture_paths::fixtures;

// Provenance and execution use the same installed-artifact selection.
#[expect(
    clippy::disallowed_methods,
    reason = "The launcher alone selects an explicitly installed artifact"
)]
pub(super) fn executable(program: &Path) -> std::path::PathBuf {
    if program == Path::new(env!("CARGO_BIN_EXE_biomcp"))
        && let Some(installed) = std::env::var_os("BIOMCP_TEST_EXECUTABLE")
    {
        return installed.into();
    }
    program.to_owned()
}

pub(super) fn arguments(args: &[String], globals: &[String]) -> Vec<String> {
    let mut result = args.to_vec();
    let position = result
        .iter()
        .position(|arg| arg == "--")
        .unwrap_or(result.len());
    result.splice(position..position, globals.iter().cloned());
    result
}

// Only this module knows the build checkout; fixtures may be copied elsewhere.
pub(super) fn checkout() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

#[expect(
    clippy::disallowed_methods,
    reason = "Installed runners read source expectations from prepared fixtures"
)]
pub(super) fn proof_input(relative: &str) -> std::path::PathBuf {
    std::env::var_os("BIOMCP_TEST_FIXTURES")
        .map_or_else(
            || checkout().join("../.."),
            |root| std::path::PathBuf::from(root).join("support"),
        )
        .join(relative)
}

pub(super) fn fixture_text(relative: &str) -> Result<String, String> {
    let path = fixtures().join(relative);
    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

// Feature ownership travels with the runner when installed fixtures are copied.
pub(super) fn feature_list() -> &'static str {
    include_str!("../../../../sdlc/features.md")
}

// Native command ceilings travel with the copied fixtures for both test targets.
tool_only! {
pub(super) fn native_budget(key: &str) -> Result<usize, String> {
    let limits: std::collections::BTreeMap<String, usize> =
        serde_saphyr::from_str(&fixture_text("native-budgets.yaml")?)
            .map_err(|error| error.to_string())?;
    limits
        .get(key)
        .copied()
        .ok_or_else(|| format!("unmeasured native proof: {key}"))
}
}

tool_only! {
// Required explicit historical wire-compatibility input at the launcher boundary.
#[expect(
    clippy::disallowed_methods,
    reason = "The launcher reads the explicit installed baseline path"
)]
pub(super) fn typed_baseline() -> Option<std::path::PathBuf> {
    std::env::var_os("BIOMCP_TYPED_BASELINE").map(std::path::PathBuf::from)
}
}

/// A case's configuration with the publisher dataset age limit pinned, so a
/// fixture's date never turns old as the calendar moves. Age cases set their own.
pub(super) fn case_config(case: &super::case_data::Case) -> serde_json::Value {
    let mut config = case.config.clone().unwrap_or_else(|| serde_json::json!({}));
    if let Some(map) = config.as_object_mut() {
        map.entry("source_data_max_age_days")
            .or_insert_with(|| serde_json::Value::from(1_000_000));
    }
    config
}

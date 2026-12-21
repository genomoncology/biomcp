//! Isolate child home, config, cache and credentials while retaining OS and coverage settings.
#![expect(
    clippy::disallowed_methods,
    reason = "The shared test launcher owns child environment and executable selection"
)]
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};
/// Child environment paths rooted in each isolated test environment.
pub const ENV_PATHS: &[(&str, &str)] = &[
    ("HOME", "home"),
    ("USERPROFILE", "home"),
    ("APPDATA", "config"),
    ("LOCALAPPDATA", "cache"),
    ("XDG_CONFIG_HOME", "config"),
    ("XDG_CACHE_HOME", "cache"),
];
/// Create an isolated temporary environment.
pub fn new() -> io::Result<tempfile::TempDir> {
    let root = tempfile::Builder::new()
        .prefix("biomcp-")
        .tempdir_in(visible_temp())?;
    for directory in ["home", "config", "cache"] {
        fs::create_dir(root.path().join(directory))?;
    }
    Ok(root)
}
/// MCP refuses a save whose resolved path passes through a hidden folder, and children run in
/// the root, so the root avoids a system temporary folder that sits under a hidden folder.
fn visible_temp() -> PathBuf {
    let system = std::env::temp_dir();
    #[cfg(unix)]
    let candidates = [
        system.clone(),
        PathBuf::from("/var/tmp"),
        PathBuf::from("/tmp"),
    ];
    #[cfg(not(unix))]
    let candidates = [system.clone()];
    candidates
        .iter()
        .find_map(|candidate| {
            let resolved = fs::canonicalize(candidate).ok()?;
            let hidden = resolved
                .iter()
                .any(|part| part.to_string_lossy().starts_with('.'));
            // macOS links /var and /tmp into /private, and the product refuses a linked store.
            // Windows resolves to a verbatim path that child programs may not accept.
            let usable = if cfg!(unix) {
                resolved
            } else {
                candidate.clone()
            };
            (!hidden).then_some(usable)
        })
        .unwrap_or(system)
}
/// Launch a child with isolated home, config, cache and credentials.
pub fn command(program: &Path, root: &Path, args: &[String]) -> Command {
    let mut command = Command::new(program);
    command
        .args(args)
        .env_clear()
        .envs(ENV_PATHS.iter().map(|(key, path)| (key, root.join(path))))
        .current_dir(root);
    // Winsock needs SystemRoot. Child-only product coverage uses the parent's profile pattern.
    // The load test's SQLite notes come from the product child, not the test runner.
    for name in [
        "SystemRoot",
        "LLVM_PROFILE_FILE",
        "BIOMCP_SQLITE_DIAGNOSTICS",
    ] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    command
}

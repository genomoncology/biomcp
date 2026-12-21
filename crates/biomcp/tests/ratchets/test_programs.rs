//! Each crate links one integration test program, plus any custom trial runner (1454).
use super::Check;
use std::{fs, path::Path};
use toml::Value;

// Linking dominates test build time, so a new tests/*.rs file joins its crate's program as a module.
pub(super) fn check(root: &Path) -> Check {
    let crates = root.join("crates");
    if !crates.exists() {
        return Ok(());
    }
    let mut failures = Vec::new();
    for entry in fs::read_dir(crates)? {
        let crate_root = entry?.path();
        let files = top_level_tests(&crate_root.join("tests"))?;
        if files.is_empty() {
            continue;
        }
        let relative = crate_root
            .strip_prefix(root)?
            .to_string_lossy()
            .replace('\\', "/");
        let manifest: Value = toml::from_str(&fs::read_to_string(crate_root.join("Cargo.toml"))?)?;
        failures.extend(crate_failures(&crate_root, &relative, &manifest, &files));
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n").into())
    }
}

fn top_level_tests(tests: &Path) -> Result<Vec<String>, std::io::Error> {
    let mut files = Vec::new();
    if tests.is_dir() {
        for entry in fs::read_dir(tests)? {
            let path = entry?.path();
            if path.is_file() && path.extension().is_some_and(|extension| extension == "rs") {
                files.push(
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }
    files.sort();
    Ok(files)
}

fn crate_failures(
    crate_root: &Path,
    relative: &str,
    manifest: &Value,
    files: &[String],
) -> Vec<String> {
    let mut failures = Vec::new();
    if manifest
        .get("package")
        .and_then(|package| package.get("autotests"))
        != Some(&Value::Boolean(false))
    {
        failures.push(format!(
            "{relative}/Cargo.toml: tests need autotests = false and listed programs"
        ));
    }
    let targets: Vec<_> = manifest
        .get("test")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut roots = Vec::new();
    let mut harnessed = Vec::new();
    for target in &targets {
        let name = target
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let path = target
            .get("path")
            .and_then(Value::as_str)
            .map_or_else(|| format!("tests/{name}.rs"), str::to_owned);
        if target
            .get("harness")
            .and_then(Value::as_bool)
            .unwrap_or(true)
        {
            harnessed.push(name.to_owned());
        }
        roots.push((
            path.trim_start_matches("tests/").to_owned(),
            fs::read_to_string(crate_root.join(&path)).unwrap_or_default(),
        ));
    }
    if harnessed.len() > 1 {
        failures.push(format!(
            "{relative}/Cargo.toml: one libtest program, not {}",
            harnessed.join(", ")
        ));
    }
    for file in files {
        let declared = roots
            .iter()
            .any(|(root, text)| root == file || text.contains(&format!("#[path = \"{file}\"]")));
        if !declared {
            failures.push(format!(
                "{relative}/tests/{file}: not a module of a listed test program"
            ));
        }
    }
    failures
}

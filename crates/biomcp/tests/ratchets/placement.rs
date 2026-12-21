#[path = "placement_allowlist.rs"]
mod allowlist;
use super::{Check, label_section_placement, rust_files, source};
use std::{fs, path::Path};

pub(super) fn check(root: &Path) -> Check {
    let crates = root.join("crates");
    if !crates.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(crates)? {
        let crate_root = entry?.path();
        for directory in ["src", "tests"] {
            for path in rust_files(&crate_root.join(directory))? {
                let relative = path
                    .strip_prefix(root)?
                    .to_string_lossy()
                    .replace('\\', "/");
                let tokens = source::tokens(&fs::read_to_string(&path)?);
                let unlisted_test = tokens.iter().enumerate().any(|(index, token)| {
                    let test =
                    token == "#"
                        && tokens.get(index + 1).is_some_and(|v| v == "[")
                        && tokens
                            .iter()
                            .skip(index + 2)
                            .take_while(|v| v.as_str() != "]")
                            .collect::<Vec<_>>()
                            .windows(2)
                            .any(|v| matches!(v, [left, right] if right.as_str() == "test" && matches!(left.as_str(), "," | ":")))
                        || tokens.get(index..index + 4).is_some_and(|v| v == ["#", "[", "test", "]"]);
                    test && !label_section_placement::allows(&relative, tokens.get(index..index + 6))
                });
                if unlisted_test && !allowlist::ALLOWED.iter().any(|(file, _)| *file == relative) {
                    return Err(format!("{relative}: inline test outside listed locations").into());
                }
            }
        }
    }
    let architecture = root.join("sdlc/planning/architecture.md");
    if architecture.exists() {
        documentation(&fs::read_to_string(architecture)?)?;
    }
    Ok(())
}

fn documentation(text: &str) -> Check {
    let section = text
        .split("### 10.4 ")
        .nth(1)
        .ok_or("missing test placement section")?
        .split("## 11.")
        .next()
        .ok_or("missing following architecture section")?;
    let listed: Vec<_> = section
        .lines()
        .filter(|line| line.starts_with("| `crates/"))
        .collect();
    let expected: Vec<_> = allowlist::ALLOWED
        .iter()
        .map(|(path, reason)| format!("| `{path}` | {reason} |"))
        .collect();
    if listed != expected {
        return Err("architecture 10.4 differs from the reasoned test-file list".into());
    }
    Ok(())
}

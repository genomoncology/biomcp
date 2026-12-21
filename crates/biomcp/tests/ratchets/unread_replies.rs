//! Every recording folder under tests/replies has a reader, so no recording stands for behavior
//! nothing checks (1338). A folder holds recordings when `<folder>/<source>/<sha256>.json` exists.
//! It is read when a case or proof names it as `replay`, a quoted path with a slash names it, or a
//! quoted `replies/` path names it or one of its source folders. A parent path never names a child.
use super::Check;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

/// Folders that code reaches by joining a name at runtime, with the code that does it.
const BUILT: &[(&str, &str)] = &[
    (
        "article/fulltext/live-results",
        "scripts/article_licenses.py reads the evidence in tests/replies/article/licenses.json",
    ),
    ("article/pdf/timeout", "crates/biomcp/tests/runner/pdf.rs"),
    (
        "article/pdf/unavailable",
        "crates/biomcp/tests/runner/pdf.rs",
    ),
    (
        "article/search/synthetic-deadline",
        "crates/biomcp-query/tests/article_search.rs",
    ),
    (
        "article/search/synthetic-retry",
        "crates/biomcp-query/tests/article_search.rs",
    ),
    (
        "configuration-examples",
        "scripts/configuration_examples.py",
    ),
    (
        "help-examples",
        "crates/biomcp/tests/runner/help_examples.rs",
    ),
    (
        "key-check/could-not-check",
        "crates/biomcp/tests/runner/key_check.rs",
    ),
    (
        "key-check/rejected",
        "crates/biomcp/tests/runner/key_check.rs",
    ),
    (
        "key-check/working",
        "crates/biomcp/tests/runner/key_check.rs",
    ),
    (
        "saved/changed/day2",
        "crates/biomcp/tests/runner/saved_files.rs",
    ),
];
const SCANNED: &[&str] = &["crates", "scripts", "release", "tests", "Makefile"];
const TEXT: &[&str] = &["rs", "py", "json", "yaml", "yml", "toml", "sh"];

pub(super) fn check(root: &Path) -> Check {
    unread(root, BUILT)
}

pub(super) fn unread(root: &Path, built: &[(&str, &str)]) -> Check {
    let replies = root.join("tests/replies");
    if !replies.exists() {
        return Ok(());
    }
    let mut folders = BTreeSet::new();
    recordings(&replies, &replies, &mut folders)?;
    let mut named = BTreeSet::new();
    for path in SCANNED
        .iter()
        .flat_map(|top| texts(&root.join(top), &replies))
    {
        match fs::read_to_string(path?) {
            Ok(text) => names(&text, &replies, &mut named),
            // Binary files name no folder.
            Err(error) if error.kind() == std::io::ErrorKind::InvalidData => {}
            Err(error) => return Err(error.into()),
        }
    }
    let mut problems = Vec::new();
    for (folder, _) in built {
        if !folders.contains(*folder) {
            problems.push(format!(
                "tests/replies/{folder} is listed as code-built but holds no recordings"
            ));
        }
        named.insert((*folder).to_owned());
    }
    for folder in folders.difference(&named) {
        problems.push(format!(
            "tests/replies/{folder} holds recordings that no case, proof or code names (1338)"
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n").into())
    }
}

fn recordings(replies: &Path, directory: &Path, folders: &mut BTreeSet<String>) -> Check {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            recordings(replies, &path, folders)?;
        } else if recording(&path.file_name().unwrap_or_default().to_string_lossy())
            && let Some(folder) = path.parent().and_then(Path::parent)
            && let Ok(relative) = folder.strip_prefix(replies)
        {
            folders.insert(relative.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

fn recording(name: &str) -> bool {
    let stem = name
        .strip_suffix(".json")
        .or_else(|| name.strip_suffix(".bin"));
    let hash = stem.map(|stem| stem.split_once('-').map_or(stem, |(hash, _)| hash));
    hash.is_some_and(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn texts(path: &Path, replies: &Path) -> Vec<std::io::Result<PathBuf>> {
    let skip = ["target", "node_modules", ".git"];
    if path == replies
        || path
            .file_name()
            .is_some_and(|name| skip.iter().any(|s| name == *s))
    {
        return Vec::new();
    }
    if path.is_file() {
        let text = path
            .extension()
            .is_none_or(|e| TEXT.iter().any(|t| e == *t));
        return if text {
            vec![Ok(path.to_owned())]
        } else {
            Vec::new()
        };
    }
    match fs::read_dir(path) {
        Ok(entries) => entries
            .flat_map(|entry| match entry {
                Ok(entry) => texts(&entry.path(), replies),
                Err(error) => vec![Err(error)],
            })
            .collect(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => vec![Err(error)],
    }
}

fn names(text: &str, replies: &Path, named: &mut BTreeSet<String>) {
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line
            .strip_prefix("\"replay\"")
            .or_else(|| line.strip_prefix("replay"))
            && let Some(value) = rest.trim_start().strip_prefix(':')
        {
            named.insert(
                value
                    .trim()
                    .trim_end_matches(',')
                    .trim_matches('"')
                    .to_owned(),
            );
        }
    }
    let path_char = |c: char| c.is_ascii_alphanumeric() || "_./-".contains(c);
    for quote in ['"', '\''] {
        for piece in text
            .split(quote)
            .filter(|p| !p.is_empty() && p.chars().all(path_char))
        {
            match piece.split_once("replies/") {
                Some((_, path)) => reached(path.trim_matches('/'), replies, named),
                None if piece.contains('/') => {
                    named.insert(piece.trim_matches('/').to_owned());
                }
                None => {}
            }
        }
    }
}

/// A `replies/` path names its folder, the folder of a source folder, or a recording's folder.
fn reached(path: &str, replies: &Path, named: &mut BTreeSet<String>) {
    let mut parts: Vec<&str> = path.split('/').collect();
    if parts.last().is_some_and(|last| last.contains('.')) {
        if !parts.last().is_some_and(|last| recording(last)) || parts.len() < 3 {
            return;
        }
        parts.truncate(parts.len() - 2);
    } else if fs::read_dir(replies.join(path)).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| recording(&e.file_name().to_string_lossy()))
    }) {
        parts.pop();
    }
    named.insert(parts.join("/"));
}

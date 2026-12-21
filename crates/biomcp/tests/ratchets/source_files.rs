//! Report independent file contracts without hiding later categories.
use super::{Check, tokens};
use std::{collections::BTreeSet, fs, path::Path};

pub(super) fn check(root: &Path) -> Check {
    let sqlite = super::super::dependencies::sqlite_aliases(root)?;
    let mut keys = BTreeSet::new();
    let crates = root.join("crates");
    let mut checks = Vec::new();
    if !crates.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(crates)? {
        let crate_root = entry?.path();
        let shared_tests = crate_root
            .file_name()
            .is_some_and(|name| name == "biomcp-test-support");
        if shared_tests {
            let manifest: toml::Value =
                toml::from_str(&fs::read_to_string(crate_root.join("Cargo.toml"))?)?;
            if manifest
                .get("package")
                .and_then(|package| package.get("publish"))
                .and_then(toml::Value::as_bool)
                != Some(false)
            {
                return Err("biomcp-test-support must declare publish=false".into());
            }
        }
        for path in super::super::rust_files(&crate_root.join("tests"))? {
            let text = fs::read_to_string(&path)?;
            let relative = path
                .strip_prefix(root)?
                .to_string_lossy()
                .replace('\\', "/");
            checks.push(test(&relative, &text));
        }
        for path in super::super::rust_files(&crate_root.join("src"))? {
            let text = fs::read_to_string(&path)?;
            let relative = path
                .strip_prefix(root)?
                .to_string_lossy()
                .replace('\\', "/");
            // This explicit dev-dependency owner contains fixtures, so product-only
            // I/O and interior-state ownership rules do not apply. General source
            // placement and module checks still scan its src directory independently.
            checks.push(if shared_tests {
                test(&relative, &text)
            } else {
                source(root, &relative, &text, &sqlite, &mut keys)
            });
        }
    }
    super::super::diagnostics(checks)
}

fn test(path: &str, text: &str) -> Check {
    let mut checks = vec![super::tool_modes(path, text)];
    if path.starts_with("crates/biomcp/tests/")
        && path != "crates/biomcp/tests/runner/launch.rs"
        && tokens(text)
            .iter()
            .any(|token| token == "\"CARGO_MANIFEST_DIR\"")
    {
        checks.push(super::fail(
            path,
            "test fixture paths belong in shared support/fixtures.rs",
        ));
    }
    super::super::diagnostics(checks)
}

/// The resolver's files, the only ones that make a `SearchName` (1420). A function-level lint
/// expectation for another reason must not let any other file make one.
const STATES_SEARCH_NAMES: [&str; 3] = [
    "crates/biomcp-query/src/drug/search_names.rs",
    "crates/biomcp-query/src/drug/name_fit.rs",
    "crates/biomcp-query/src/pgx/names.rs",
];

/// The resolver's one escape for a search sent as typed (1426).
const TYPED_SEARCH: &str = "crates/biomcp-query/src/drug/name_fit.rs";

/// The reviewed callers of that escape, each saying which case sends its terms as typed (1426
/// review): a new caller is reviewed here, not added unseen.
const SENDS_TYPED: [&str; 8] = [
    "crates/biomcp-query/src/drug/name_fit.rs",
    "crates/biomcp-query/src/drug/search_names.rs",
    "crates/biomcp-query/src/adverse_event.rs",
    "crates/biomcp-query/src/article/sources.rs",
    "crates/biomcp-query/src/pgx/names.rs",
    "crates/biomcp-query/src/pgx/search.rs",
    "crates/biomcp-query/src/trial/drug_names.rs",
    "crates/biomcp-query/src/trial/nci.rs",
];

fn source(
    root: &Path,
    path: &str,
    text: &str,
    sqlite: &[String],
    keys: &mut BTreeSet<String>,
) -> Check {
    let input = tokens(text);
    let mut checks = vec![
        super::adapter_helpers(path, &input),
        super::attributes(path, &input),
        super::references(root, path, text, &input, sqlite, keys),
    ];
    if !path.ends_with("_tests.rs") {
        checks.push(super::super::errors::signatures(text));
    }
    if path.starts_with("crates/biodata/src/") && !path.ends_with("/error.rs") {
        let declaration =
            fs::read_to_string(root.join("crates/biodata/src/error.rs")).unwrap_or_default();
        checks.push(super::super::errors::display_codes(&declaration, text));
    }
    if !STATES_SEARCH_NAMES.contains(&path)
        && input.windows(4).any(|part| {
            matches!(part, [name, a, b, call] if name == "SearchName" && a == ":" && b == ":" && call == "stated")
        })
    {
        checks.push(super::fail(path, "only the drug resolver states search names (1420)"));
    }
    if path != TYPED_SEARCH
        && input.windows(4).any(|part| {
            matches!(part, [name, a, b, call] if name == "ResolvedSearch" && a == ":" && b == ":" && call == "as_typed")
        })
    {
        checks.push(super::fail(path, "only the drug resolver sends a search as typed (1426)"));
    }
    if !SENDS_TYPED.contains(&path) && input.iter().any(|token| token == "typed_search") {
        checks.push(super::fail(
            path,
            "only reviewed callers send a search as typed (1426)",
        ));
    }
    if input.windows(2).any(|part| {
        matches!(part, [name, alias] if (name == "SearchName" || name == "ResolvedSearch") && alias == "as")
    }) {
        checks.push(super::fail(
            path,
            "SearchName and ResolvedSearch are not renamed, so the resolver check sees them",
        ));
    }
    if path != "crates/biomcp-types/src/response/source.rs"
        && path != "crates/biomcp-adapters/src/registry.rs"
        && input.windows(3).any(|part|
            matches!(part, [before, name, open] if before != ">" && name == "SourceOutcome" && open == "{"))
    {
        checks.push(super::fail(path, "source outcomes require registry terms"));
    }
    super::super::diagnostics(checks)
}

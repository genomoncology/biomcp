//! A 1.0.x build keeps what 1.0.0 had (1654). 1.1 starts a new record.
use std::{collections::BTreeSet, fs};

type Check = Result<(), Box<dyn std::error::Error>>;

/// 1.0.0's own command reference, from its release commit. Never regenerate it.
const SAVED: &str = include_str!("../../../../tests/compatibility/1.0.0/commands.md");

/// Every command, argument, option, short form, section and listed value a command reference names.
fn named(reference: &str) -> BTreeSet<String> {
    let (mut command, mut owner) = ("", "");
    let mut names = BTreeSet::new();
    for line in reference.lines() {
        let text = line.trim_start();
        if let Some(heading) = line.strip_prefix("## ") {
            command = heading;
            names.insert(command.to_owned());
        } else if let Some((word, _)) = line
            .strip_prefix("- `")
            .and_then(|rest| rest.split_once('`'))
        {
            names.insert(format!("{command} {word}"));
        } else if let Some(values) = text.strip_prefix("[possible values: ") {
            for value in values.trim_end_matches(']').split(", ") {
                names.insert(format!("{command} {owner} {value}"));
            }
        } else if line.len() - text.len() < 10 && text.starts_with(['-', '<', '[']) {
            // "  -l, --limit <limit>" names two options; "  [bundle]" is a positional argument.
            owner = "argument";
            for word in text.split_whitespace().take_while(|w| w.starts_with('-')) {
                owner = word.split([',', ':', '[', '=']).next().unwrap_or(word);
                names.insert(format!("{command} {owner}"));
            }
        }
    }
    names
}

#[test]
fn every_command_option_and_listed_value_of_1_0_0_remains() -> Check {
    let documents = super::reference::documents()?;
    let (_, reference) = documents
        .iter()
        .find(|(name, _)| *name == "docs/reference/commands.md")
        .ok_or("no command reference")?;
    let now = named(reference);
    let lost: Vec<_> = named(SAVED).difference(&now).cloned().collect();
    assert!(
        lost.is_empty(),
        "1.0.0 had these and this build doesn't:\n{}",
        lost.join("\n")
    );
    Ok(())
}

#[test]
fn the_cache_file_1_0_0_opens_keeps_its_versions() -> Check {
    let home = tempfile::tempdir()?;
    let folder = home.path().to_path_buf();
    let shared = folder.join("biomcp/cache-1-5.sqlite");
    fs::create_dir_all(folder.join("biomcp"))?;
    fs::write(&shared, "")?;
    let opened = crate::paths::cache(Some(folder.clone()), None, Some(folder));
    let versions = (biomcp_fetch::VERSION, biomcp_query::store::OWNER.version);
    assert!(
        opened != Some(shared) || versions == (10, 7),
        "this build opens 1.0.0's cache-1-5.sqlite with cache and query versions {versions:?}, \
         and 1.0.0 reads only (10, 7); a new version needs a new file name"
    );
    Ok(())
}

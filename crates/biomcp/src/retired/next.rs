//! The replacement for a retired spelling, written out for the request it came in.
//!
//! The candidate is the same request with the retired option renamed, or with an option
//! that was dropped left out. It is offered only when the grammar accepts it and nothing
//! in it is retired, so the next call never repeats the refusal.
use biomcp_types::{ErrorMessage, Step};
use std::ffi::OsString;

/// Retired option spellings and the option that took their place.
const RENAMES: &[(&str, &str)] = &[
    ("-k", "--query"),
    ("-g", "--gene"),
    ("--region", "--source"),
    ("--type", "--source"),
];
/// Region words and the source that now answers for them.
const REGIONS: &[(&str, &str)] = &[("who", "who-pq"), ("eu", "ema"), ("europe", "ema")];
/// Options whose search was dropped; the request runs without them.
const DROPPED: &[&str] = &["--drug", "-d"];

/// The next call for a retired request, when one checks.
pub(crate) fn steps(root: &clap::Command, args: &[OsString], message: ErrorMessage) -> Vec<Step> {
    if message == ErrorMessage::DiseaseName {
        return disease_search(root, args).into_iter().collect();
    }
    if matches!(
        message,
        ErrorMessage::DrugTargetRemoved | ErrorMessage::DrugsRemoved
    ) {
        return protein_drugs(root, args).into_iter().collect();
    }
    let replacement: &[&str] = match message {
        ErrorMessage::Dropped => super::words(root, args)
            .and_then(|words| super::python_replacement(&words.positional))
            .unwrap_or_default(),
        ErrorMessage::CacheMaintenance => &["store", "clean"],
        ErrorMessage::CacheReport => &["help", "store"],
        ErrorMessage::SearchAll => &["help", "search"],
        _ => &[],
    };
    if !replacement.is_empty() {
        return vec![Step {
            kind: biomcp_types::StepKind::Configure,
            args: replacement.iter().map(|word| (*word).into()).collect(),
            options: Default::default(),
        }];
    }
    let renamed = rename(args);
    let candidates = [Some(renamed.clone()), drop(&renamed), Some(args.to_vec())];
    candidates
        .into_iter()
        .flatten()
        .find_map(|candidate| checked(root, &candidate))
        .into_iter()
        .collect()
}

fn disease_search(root: &clap::Command, args: &[OsString]) -> Option<Step> {
    let words = super::words(root, args)?;
    let ["get", "disease", name, ..] = words.positional.as_slice() else {
        return None;
    };
    checked(
        root,
        &[
            "search".into(),
            "disease".into(),
            "--".into(),
            (*name).into(),
        ],
    )
}

/// The drugs acting on the protein that `search drug --target ID` or `gene drugs ID` named.
fn protein_drugs(root: &clap::Command, args: &[OsString]) -> Option<Step> {
    let mut words = args.iter().map(|word| word.to_str());
    let id = loop {
        match words.next()?? {
            "--target" | "drugs" => break words.next()??,
            word => {
                if let Some(id) = word.strip_prefix("--target=") {
                    break id;
                }
            }
        }
    };
    if id.starts_with('-') {
        return None;
    }
    checked(
        root,
        &["get".into(), "protein".into(), id.into(), "chembl".into()],
    )
}

fn rename(args: &[OsString]) -> Vec<OsString> {
    let has_source = args.iter().any(|word| {
        word.to_str()
            .is_some_and(|word| word == "--source" || word.starts_with("--source="))
    });
    let mut result = Vec::with_capacity(args.len());
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let renamed = word.to_str().and_then(|text| {
            let (_, to) = RENAMES.iter().find(|(from, _)| *from == text)?;
            (*to != "--source" || !has_source).then_some(*to)
        });
        let Some(to) = renamed else {
            result.push(word.clone());
            continue;
        };
        result.push(to.into());
        if let Some(value) = words.next() {
            let text = value.to_str().unwrap_or_default().to_ascii_lowercase();
            let mapped = REGIONS
                .iter()
                .find(|(region, _)| *region == text)
                .filter(|_| word.to_str() == Some("--region"))
                .map_or_else(|| value.clone(), |(_, source)| (*source).into());
            result.push(mapped);
        }
    }
    result
}

fn drop(args: &[OsString]) -> Option<Vec<OsString>> {
    let (index, width) = args
        .iter()
        .take_while(|word| *word != "--")
        .enumerate()
        .find_map(|(index, word)| {
            let word = word.to_str()?;
            let (flag, width) = word
                .split_once('=')
                .map_or((word, 2), |(flag, _)| (flag, 1));
            DROPPED.contains(&flag).then_some((index, width))
        })?;
    let mut args = args.to_vec();
    args.drain(index..(index + width).min(args.len()));
    Some(args)
}

/// A candidate's call, when that call is not retired too.
fn checked(root: &clap::Command, args: &[OsString]) -> Option<Step> {
    let step = crate::grammar::candidate(root, args)?;
    let words = step
        .args
        .iter()
        .map(|word| OsString::from(&**word))
        .collect::<Vec<_>>();
    super::message(root, &words).is_none().then_some(step)
}

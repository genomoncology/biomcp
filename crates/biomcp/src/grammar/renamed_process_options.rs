//! Refuse the former underscore spellings of process options.
use clap::Command;

/// The configuration field IDs keep the old spelling while the public flags use dashes.
pub(super) fn usage(
    root: &Command,
    command: &Command,
    path: &[&str],
    spelling: &str,
    args: &[std::ffi::OsString],
) -> Option<biomcp_types::UsageArguments> {
    use biomcp_types::{ErrorMessage, Step, StepKind, UsageArguments};
    let old = spelling.split('=').next()?;
    let id = old.strip_prefix("--")?;
    if !matches!(
        id,
        "source_pacing" | "http_max_calls" | "http_max_connections"
    ) {
        return None;
    }
    let option = root
        .get_arguments()
        .chain(command.get_arguments())
        .find(|argument| {
            argument.get_id() == id
                && argument
                    .get_long()
                    .is_some_and(|long| long == id.replace('_', "-"))
        })?;
    let new = format!("--{}", option.get_long()?);
    let corrected = corrected_call(root, args, old, &new, id).unwrap_or_else(|| {
        path.iter()
            .copied()
            .map(Box::from)
            .chain([new.clone().into_boxed_str(), "<value>".into()])
            .collect()
    });
    Some(UsageArguments {
        argument: Some(old.into()),
        message: Some(ErrorMessage::ArgumentUnknown),
        valid_values: Some([biodata::Text::new(&new).ok()?].into()),
        next: vec![Step {
            kind: StepKind::Configure,
            args: corrected,
            options: Default::default(),
        }],
    })
}

fn corrected_call(
    root: &Command,
    args: &[std::ffi::OsString],
    old: &str,
    new: &str,
    id: &str,
) -> Option<Box<[Box<str>]>> {
    let mut words = args
        .iter()
        .map(|word| word.to_str())
        .collect::<Option<Vec<_>>>()?;
    let index = words
        .iter()
        .take_while(|word| **word != "--")
        .position(|word| word.split('=').next() == Some(old))?;
    let value = words.get(index)?.split_once('=').map(|(_, value)| value);
    let input = value.or_else(|| words.get(index + 1).copied())?;
    if id == "source_pacing" {
        let pacing = crate::config::file::pacing(serde_json::from_str(input).ok()?).ok()?;
        biomcp_query::sources::source_pacing(&pacing).ok()?;
    } else {
        input.parse::<std::num::NonZeroUsize>().ok()?;
    }
    let option = value.map_or_else(|| new.to_owned(), |value| format!("{new}={value}"));
    *words.get_mut(index)? = &option;
    root.clone()
        .try_get_matches_from(std::iter::once("biomcp").chain(words.iter().copied()))
        .ok()?;
    Some(words.into_iter().map(Box::from).collect())
}

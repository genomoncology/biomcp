//! Say which saved command was meant when `biomcp saved` is given none, or a word that is not one.
use biodata::Text;
use biomcp_types::{ErrorMessage, Step, StepKind, UsageArguments, UsageError};
use clap::Command;

/// The refusal for words that do not reach a saved command; None when they reach one.
pub(crate) fn refusal(words: &[&str]) -> Option<UsageError> {
    let grammar = crate::saved::grammar();
    let mut command = &grammar;
    let mut known = 0;
    for word in words {
        command.get_subcommands().next()?;
        let Some(child) = command.find_subcommand(word) else {
            break;
        };
        command = child;
        known += 1;
    }
    command.get_subcommands().next()?;
    // `saved list` reads as a request to see what is saved.
    let next: &[&str] = if words.first() == Some(&"list") {
        &["saved", "show"]
    } else {
        &["help", "saved"]
    };
    let mut commands = Vec::new();
    leaves(&grammar, "", &mut commands);
    Some(UsageError::Arguments(UsageArguments {
        argument: wrong(words.get(..=known).unwrap_or(words)),
        message: Some(ErrorMessage::Arguments),
        valid_values: Some(commands.into()),
        next: vec![Step {
            kind: StepKind::Configure,
            args: next.iter().map(|word| (*word).into()).collect(),
            options: Default::default(),
        }],
    }))
}

/// The words up to the wrong one, as typed. A word with a digit or symbol, or a long one, may be
/// a pasted key, so it is left out.
fn wrong(words: &[&str]) -> Option<Box<str>> {
    let words: Vec<_> = words
        .iter()
        .copied()
        .take_while(|word| {
            word.len() <= 20
                && word.starts_with(|c: char| c.is_ascii_alphabetic())
                && word.chars().all(|c| c.is_ascii_alphabetic() || c == '-')
        })
        .collect();
    (!words.is_empty()).then(|| words.join(" ").into())
}

fn leaves(command: &Command, path: &str, found: &mut Vec<Text>) {
    for child in command.get_subcommands() {
        let path = format!("{path} {}", child.get_name());
        if child.get_subcommands().next().is_some() {
            leaves(child, &path, found);
        } else {
            found.extend(Text::new(path.trim()));
        }
    }
}

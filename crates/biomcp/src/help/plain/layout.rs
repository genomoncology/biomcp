//! Wrap plain help to the terminal and pick the words that fit on a line.
use biomcp_types::HelpArgument;
use std::io;

/// The widest left column before a description moves to its own line.
const COLUMN: usize = 34;

/// A page being written.
pub(super) struct Page {
    pub(super) out: String,
    pub(super) width: usize,
}
impl Page {
    pub(super) fn new(width: usize) -> Self {
        Self {
            out: String::new(),
            width,
        }
    }

    pub(super) fn rows(&mut self, rows: &[(String, &str)], text: impl Fn(&str) -> String) {
        let column = rows
            .iter()
            .map(|(left, _)| left.chars().count() + 4)
            .filter(|width| *width <= COLUMN)
            .max()
            .unwrap_or(COLUMN)
            .min(self.width / 2);
        for (left, right) in rows {
            self.row("  ", left, &text(right), column);
        }
    }

    /// `lead` and `left`, then `right` wrapped in its own column.
    pub(super) fn row(&mut self, lead: &str, left: &str, right: &str, column: usize) {
        let start = format!("{lead}{left}");
        let rest = " ".repeat(column);
        if start.chars().count() + 2 > column {
            self.line(&start);
            self.wrap(right, &rest, &rest);
        } else {
            self.wrap(right, &format!("{start:<column$}"), &rest);
        }
    }

    pub(super) fn wrap(&mut self, text: &str, first: &str, rest: &str) {
        let mut line = first.to_owned();
        let mut used = line.chars().count();
        let mut empty = true;
        for word in text.split(' ') {
            let length = word.chars().count();
            if !empty && used + 1 + length > self.width {
                self.line(&line);
                line = rest.to_owned();
                used = line.chars().count();
                empty = true;
            }
            if !empty {
                line.push(' ');
                used += 1;
            }
            line.push_str(word);
            used += length;
            empty = false;
        }
        self.line(&line);
    }

    pub(super) fn line(&mut self, text: &str) {
        self.out.push_str(text.trim_end());
        self.out.push('\n');
    }

    pub(super) fn blank(&mut self) {
        self.out.push('\n');
    }
}

/// A command to copy. Double quotes, where they are safe, also work in Windows shells.
pub(super) fn shell<T: AsRef<str>>(words: &[T]) -> io::Result<String> {
    let mut line = String::from("biomcp");
    for word in words {
        let word = word.as_ref();
        let quoted = shlex::try_quote(word).map_err(io::Error::other)?;
        line.push(' ');
        if quoted != word && !word.contains(['"', '$', '`', '\\', '!', '%']) {
            line.push_str(&format!("\"{word}\""));
        } else {
            line.push_str(&quoted);
        }
    }
    Ok(line)
}

/// The option with the value that its own description gives as an example.
pub(super) fn option(argument: &HelpArgument) -> String {
    if argument.value_type == "boolean" {
        return argument.name.clone();
    }
    argument
        .description
        .split_once("example: ")
        .and_then(|(_, example)| example.split("; ").next())
        .map(|example| example.trim_end().trim_end_matches('.'))
        .map(|example| match example.strip_prefix("--") {
            Some(_) => example.to_owned(),
            None => format!("{} {example}", argument.name),
        })
        .filter(|example| !example.contains('<') && example.chars().count() + 4 <= COLUMN)
        .unwrap_or_else(|| format!("{} VALUE", argument.name))
}

/// What an argument is, without the notes on how to spell its value. A label of one or two
/// words, such as "Total.", says too little alone, so it takes the sentence after it.
pub(super) fn brief(description: &str) -> String {
    let text = description
        .split("Value form: ")
        .next()
        .unwrap_or_default()
        .trim_end();
    let label = sentence(text);
    match text.split_once('\n') {
        Some((_, rest)) if label.split(' ').count() < 3 && !rest.starts_with("Form: ") => {
            let stop = if label.ends_with('.') { "" } else { "." };
            format!("{label}{stop} {}", sentence(rest))
        }
        _ => label.to_owned(),
    }
}

/// The first sentence of the first line.
pub(super) fn sentence(text: &str) -> &str {
    let line = text.lines().next().unwrap_or_default();
    line.match_indices(". ")
        .find(|(at, _)| {
            line[at + 2..].starts_with(char::is_uppercase) && !line[..*at].ends_with("e.g")
        })
        .map_or(line, |(at, _)| &line[..=at])
}

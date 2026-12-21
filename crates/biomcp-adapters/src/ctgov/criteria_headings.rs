//! Recognize headings and list markers in the registry’s eligibility text.

/// Whether a line is an inclusion (`false`) or exclusion (`true`) heading, with any text after its colon.
pub(crate) fn heading(line: &str) -> Option<(bool, &str)> {
    let trimmed = line.trim_start_matches(|c: char| c.is_whitespace() || "#*_-".contains(c));
    let lower = trimmed.to_ascii_lowercase();
    let lower = lower.strip_prefix("key ").unwrap_or(&lower);
    [("exclusion criteria", true), ("inclusion criteria", false)]
        .into_iter()
        .find_map(|(prefix, excluded)| {
            let tail = lower.strip_prefix(prefix)?.trim_start();
            if tail.starts_with(':') {
                return Some((excluded, tail.len()));
            }
            trim(tail).is_empty().then_some((excluded, 0))
        })
        .map(|(excluded, tail)| {
            // ASCII lowercasing keeps byte offsets, so the tail is the original's suffix.
            let rest = trimmed.split_at(trimmed.len() - tail).1;
            (
                excluded,
                rest.strip_prefix(':').unwrap_or(rest).trim_start(),
            )
        })
}

fn trim(line: &str) -> &str {
    line.trim_matches(|c: char| c.is_whitespace() || "#*_-".contains(c))
}

/// A line ending in "criteria:" that is not one of the two headings, such as a cohort's
/// heading, could start a block the split would misfile. A line that starts with a list
/// marker is an item, such as "6. Any of the following cardiac criteria:".
pub(super) fn other_criteria_heading(line: &str) -> bool {
    let trimmed = trim(line);
    trimmed
        .strip_suffix(':')
        .is_some_and(|head| head.trim_end().to_ascii_lowercase().ends_with("criteria"))
        && !list_marker(trimmed)
}

/// A number or a single letter followed by "." or ")", or a bullet; `trim` already removed
/// "*" and "-".
fn list_marker(line: &str) -> bool {
    if line.starts_with(['•', '·', '+', '○', '▪']) {
        return true;
    }
    let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let label = match digits {
        0 => line
            .chars()
            .next()
            .filter(char::is_ascii_alphabetic)
            .map_or(0, |_| 1),
        n => n,
    };
    label > 0
        && line
            .get(label..)
            .is_some_and(|rest| rest.starts_with(['.', ')']))
}

/// A Markdown arm heading, optionally ending in an inline inclusion or exclusion label.
pub fn arm_heading(line: &str) -> Option<(&str, Option<bool>)> {
    let title = markdown_heading(line)?.trim_end_matches(':').trim_end();
    let lower = title.to_ascii_lowercase();
    for (suffix, excluded) in [
        (" exclusion criteria", true),
        (" inclusion criteria", false),
    ] {
        if let Some(name) = lower.strip_suffix(suffix)
            && arm_title(name)
        {
            return title.get(..name.len()).map(|name| (name, Some(excluded)));
        }
    }
    arm_title(&lower).then_some((title, None))
}

fn arm_title(lower: &str) -> bool {
    lower.ends_with(" arm") || lower.starts_with("arm ")
}

pub(super) fn markdown_heading(line: &str) -> Option<&str> {
    let line = line.trim_start();
    line.strip_prefix('\\')
        .unwrap_or(line)
        .strip_prefix('#')
        .map(trim)
}

/// Whether a Markdown heading could change the scope of the criteria lists.
pub fn has_unrecognized_markdown_heading(text: &str) -> bool {
    text.lines().any(|line| {
        markdown_heading(line).is_some() && arm_heading(line).is_none() && heading(line).is_none()
    })
}

pub(super) fn section(line: &str) -> Option<(bool, &str)> {
    match arm_heading(line) {
        Some((_, excluded)) => excluded.map(|excluded| (excluded, "")),
        None => heading(line),
    }
}

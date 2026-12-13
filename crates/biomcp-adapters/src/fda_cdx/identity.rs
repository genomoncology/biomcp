use biodata::{DiagnosticCell, DiagnosticDeviceId, DiagnosticDrugApplication, FdaDrugApplication};

fn parameter<'a>(href: &'a str, keys: &[&str]) -> Result<Option<&'a str>, biomcp_decode::BadReply> {
    if !href
        .strip_prefix("https://")
        .or_else(|| href.strip_prefix("http://"))
        .is_some_and(|v| v.starts_with("www.accessdata.fda.gov/"))
    {
        return Ok(None);
    }
    let Some((_, query)) = href.split_once('?') else {
        return Ok(None);
    };
    let mut found = None;
    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            if keys.iter().any(|v| key_matches(v, pair)) {
                return Err(biomcp_decode::BadReply);
            }
            continue;
        };
        if keys.iter().any(|v| key_matches(v, key)) {
            if value.is_empty() || found.is_some_and(|previous| previous != value) {
                return Err(biomcp_decode::BadReply);
            }
            found = Some(value);
        }
    }
    Ok(found)
}
fn key_matches(expected: &str, actual: &str) -> bool {
    expected.eq_ignore_ascii_case(actual)
}
fn tokens(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '/')
        .filter(|v| !v.is_empty())
}
fn applications(text: &str) -> Vec<FdaDrugApplication> {
    let mut result = Vec::new();
    let mut words = tokens(text).peekable();
    while let Some(word) = words.next() {
        let value = if matches!(word, "NDA" | "BLA") {
            // "NDA 211651/S010" names supplement 10 of application 211651.
            words
                .peek()
                .map(|v| format!("{word}{}", v.split('/').next().unwrap_or_default()))
        } else {
            Some(word.to_owned())
        };
        if let Some(id) = value.and_then(|v| v.parse::<FdaDrugApplication>().ok())
            && !result.contains(&id)
        {
            result.push(id);
        }
    }
    result
}
#[cfg(feature = "fetch")]
pub(super) enum ApplicationMention {
    Match,
    OtherKind,
    Missing,
}

#[cfg(feature = "fetch")]
/// Search the application as written in the FDA cell, even without a usable link.
pub(super) fn application_mention(text: &str, asked: &FdaDrugApplication) -> ApplicationMention {
    let Some((kind, number)) = asked.as_str().split_at_checked(3) else {
        return ApplicationMention::Missing;
    };
    let mut mention = ApplicationMention::Missing;
    let mut preceding = "";
    for word in text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
    {
        let prefixed = if word == number {
            Some(preceding)
        } else {
            word.strip_suffix(number)
                .filter(|prefix| is_application_kind(prefix))
        };
        if let Some(prefix) = prefixed {
            if !is_application_kind(prefix) || prefix.eq_ignore_ascii_case(kind) {
                return ApplicationMention::Match;
            }
            mention = ApplicationMention::OtherKind;
        }
        preceding = word;
    }
    mention
}
#[cfg(feature = "fetch")]
fn is_application_kind(word: &str) -> bool {
    word.eq_ignore_ascii_case("NDA") || word.eq_ignore_ascii_case("BLA")
}
pub(super) fn drugs(cell: &DiagnosticCell) -> (Box<[DiagnosticDrugApplication]>, bool) {
    let text = applications(&cell.text);
    let mut result = Vec::new();
    let mut conflict = false;
    for link in &cell.links {
        let number = match parameter(&link.href, &["ApplNo", "varApplNo"]) {
            Ok(Some(value)) => value,
            Ok(None) => continue,
            Err(biomcp_decode::BadReply) => {
                conflict = true;
                continue;
            }
        };
        let matching: Vec<_> = text
            .iter()
            .filter(|id| id.as_str().get(3..) == Some(number))
            .collect();
        if let [id] = matching.as_slice() {
            let label = link.label.as_deref().map(applications).unwrap_or_default();
            if !label.is_empty() && (label.len() != 1 || !label.contains(id)) {
                conflict = true;
                continue;
            }
            if !result
                .iter()
                .any(|v: &DiagnosticDrugApplication| &v.id == *id)
            {
                result.push(DiagnosticDrugApplication::new(
                    (*id).clone(),
                    link.href.clone(),
                ));
            }
        } else {
            conflict = true;
        }
    }
    if conflict {
        result.clear();
    }
    (result.into(), conflict)
}
fn linked_device(value: &str) -> Option<DiagnosticDeviceId> {
    let value = value.to_ascii_uppercase();
    if let Ok(id) = value.parse() {
        return Some(id);
    }
    let (base, sub) = value.split_at_checked(7)?;
    format!("{base}/{sub}").parse().ok()
}
pub(super) fn devices(cell: &DiagnosticCell) -> (Box<[DiagnosticDeviceId]>, bool) {
    let text: Vec<DiagnosticDeviceId> = tokens(&cell.text).filter_map(|v| v.parse().ok()).collect();
    let mut result = Vec::new();
    let mut conflict = false;
    for link in &cell.links {
        let value = match parameter(&link.href, &["ID"]) {
            Ok(Some(value)) => value,
            Ok(None) => continue,
            Err(biomcp_decode::BadReply) => {
                conflict = true;
                continue;
            }
        };
        let Some(id) = linked_device(value) else {
            continue;
        };
        let labels: Vec<DiagnosticDeviceId> = link
            .label
            .as_deref()
            .map(tokens)
            .into_iter()
            .flatten()
            .filter_map(|v| v.parse().ok())
            .collect();
        if !text.contains(&id) || (!labels.is_empty() && !labels.contains(&id)) {
            conflict = true;
        } else if !result.contains(&id) {
            result.push(id);
        }
    }
    if conflict {
        result.clear();
    }
    (result.into(), conflict)
}

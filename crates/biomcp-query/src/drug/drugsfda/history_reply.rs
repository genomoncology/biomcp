//! Build the structured label-history reply and word only the claims it supports.
use super::history::text;
use super::history_read::Search;
use super::history_search::Path;
use super::history_settle::{holds, settle};
use biomcp_adapters::drugsfda as source;
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugLabelHistory, LabelHistorySection, LabelVersion, LabelVersionMatch,
    LabelVersionState as State,
};

pub(super) fn reply(
    search: &Search<'_, '_>,
    row: &source::Application,
    section: Option<LabelHistorySection>,
    path: Path,
) -> Result<(DrugLabelHistory, bool, bool), RequestError> {
    let settled = settle(search);
    let mut body = DrugLabelHistory {
        identity: row.header(),
        section,
        answer: text("BioMCP could not tell: the answer disagrees with the versions read.")?,
        method: text(&method(path, search))?,
        versions: search.versions.len() as u32,
        first: settled
            .first
            .map(|at| matched(search, at))
            .transpose()?
            .flatten(),
        before: settled.before.and_then(|at| version(search, at, true)),
        on_or_before: settled.on_or_before,
        not_opened: (search.versions.len() - search.opened.len()) as u32,
        stopped: search.stopped,
        read: search
            .opened
            .keys()
            .filter_map(|&at| version(search, at, false))
            .collect(),
        history: Box::default(),
        sections: if section.is_none() {
            LabelHistorySection::ALL.into()
        } else {
            Box::default()
        },
    };
    let consistent = holds(search, &body);
    // Every older label was read, with no window cut, and only its section's bounds are missing.
    let older_opened = !search.omitted_earlier
        && settled.first.is_some_and(|first| {
            (0..first).all(|at| {
                search
                    .get(at)
                    .is_some_and(|o| o.state.read() || o.state == State::SectionNotBounded)
            })
        });
    if consistent {
        let page = match path {
            Path::Every(from) if search.windowed || from != 0 || body.not_opened != 0 => {
                Some(page_scope(search, from))
            }
            _ => None,
        };
        body.answer = text(&page.map_or_else(
            || answer(&body, path, search.coverage_gap, older_opened),
            |scope| page_answer(&body, &scope),
        ))?;
    } else {
        body.first = None;
        body.before = None;
        body.on_or_before = false;
    }
    let unbounded_older = consistent && body.on_or_before && older_opened;
    Ok((body, consistent, unbounded_older))
}

fn version(search: &Search<'_, '_>, at: usize, link: bool) -> Option<LabelVersion> {
    let v = search.versions.get(at)?;
    let state = search.get(at)?.state;
    Some(LabelVersion {
        record: {
            let mut record = biodata::DrugLabelVersion::new(v.submission.clone());
            record.approved = v.approved.map(Into::into);
            record.label = if link || !state.read() {
                v.label.clone()
            } else {
                None
            };
            record
        },
        state,
    })
}

fn matched(search: &Search<'_, '_>, at: usize) -> Result<Option<LabelVersionMatch>, RequestError> {
    let (Some(opened), Some(found), Some(version)) = (
        search.get(at),
        search.versions.get(at),
        version(search, at, true),
    ) else {
        return Ok(None);
    };
    let mut version = version;
    version.record.letter = found.letter.clone();
    Ok(Some(LabelVersionMatch {
        version,
        section: opened.matched_section,
        heading: {
            let mut record = biodata::DrugLabelPassage::default();
            record.heading = opened.heading.as_deref().map(text).transpose()?;
            record
        },
        sentences: opened
            .sentences
            .iter()
            .map(|s| text(s))
            .collect::<Result<_, _>>()?,
        private_use: opened.private_use,
    }))
}

/// A version's submission and its date.
fn named(v: &LabelVersion) -> String {
    match v.approved.as_ref().and_then(biodata::PublisherDate::date) {
        Some(date) => format!("{}, approved {date}", v.submission.as_str()),
        None => v.submission.as_str().to_owned(),
    }
}

fn no_match_answer(body: &DrugLabelHistory, coverage_gap: bool) -> String {
    let count = body.versions as usize;
    let read = body.read.iter().filter(|v| v.state.read()).count();
    let unread = count - read;
    let usable = body
        .read
        .iter()
        .any(|v| matches!(v.state, State::NoMatch | State::SectionAbsent));
    match body.section {
        Some(section) => {
            if unread == 0 && coverage_gap {
                format!(
                    "No matching {section} text in the labels read. Separate FDA approvals could not be checked."
                )
            } else if !usable {
                format!(
                    "BioMCP could not tell: no label version could be read for its {section} section; \
                     {unread} of {count} versions could not be read or were not opened."
                )
            } else if unread == 0 {
                format!("None of the {count} label versions has the text in its {section} section.")
            } else {
                format!(
                    "BioMCP could not tell: none of the {read} label versions read has the text in its \
                     {section} section, but {unread} of {count} could not be read or were not opened, so it \
                     may be in one of them."
                )
            }
        }
        None => {
            let n = LabelHistorySection::ALL.len();
            if unread == 0 && coverage_gap {
                format!(
                    "No matching text in any of the {n} supported sections in the labels read. Separate FDA approvals could not be checked."
                )
            } else if !usable {
                format!(
                    "BioMCP could not tell: no label version could be read across the {n} supported sections; \
                     {unread} of {count} versions could not be read or were not opened."
                )
            } else if unread == 0 {
                format!(
                    "None of the {count} label versions has the text in any of the {n} supported sections."
                )
            } else {
                format!(
                    "BioMCP could not tell: none of the {read} label versions read has the text in any of the \
                     {n} supported sections, but {unread} of {count} could not be read or were not opened, so it \
                     may be in one of them."
                )
            }
        }
    }
}

fn answer(body: &DrugLabelHistory, path: Path, coverage_gap: bool, older_opened: bool) -> String {
    let Some(first) = &body.first else {
        return no_match_answer(body, coverage_gap);
    };
    let section = body
        .section
        .or(first.section)
        .unwrap_or(LabelHistorySection::WarningsAndCautions);
    let name = named(&first.version);
    let mut said = if first.version.approved.is_none() {
        format!(
            "Text in the {section} section of {name}. Its approval date and the first appearance are uncertain."
        )
    } else if body.on_or_before && coverage_gap {
        format!(
            "Text in {section} on or before {name}. Separate FDA approvals could not be checked."
        )
    } else if body.on_or_before && older_opened {
        unbounded(body, &name)
    } else if body.on_or_before {
        format!("Text in {section} on or before {name}. Older labels remain unchecked.")
    } else if let Some(before) = &body.before {
        format!(
            "First found in the {section} section of {name}. {} lacks it.",
            named(before)
        )
    } else {
        format!("First found in the {section} section of {name}.")
    };
    let latest = if matches!(path, Path::Every(_)) {
        "The latest label read on this page"
    } else {
        "The latest label read"
    };
    // Only a confirmed miss supports the claim that this label lacks the text.
    if let Some(newest) = body.read.iter().rev().find(|v| {
        matches!(
            v.state,
            State::Match | State::NoMatch | State::SectionAbsent
        )
    }) && newest.state == State::NoMatch
        && let Some(last_match) = body.read.iter().rev().find(|v| v.state == State::Match)
    {
        said.push_str(&format!(
            " {latest}, {}, lacks it. The last match read is {}.",
            named(newest),
            named(last_match)
        ));
    }
    said
}

/// Every older label was read, but BioMCP could not tell where the section starts and ends in
/// some of them: say which, why that happens, and that the first appearance may be earlier.
fn unbounded(body: &DrugLabelHistory, name: &str) -> String {
    let older: Vec<String> = body
        .read
        .iter()
        .take_while(|v| v.state != State::Match)
        .filter(|v| v.state == State::SectionNotBounded)
        .map(named)
        .collect();
    match body.section {
        Some(section) => {
            let why = if section == LabelHistorySection::BoxedWarning {
                "Its text could be read, but not the box itself, as when the box is drawn as an image; \
                 BioMCP read the box's title and the highlights' summary where the label has them."
            } else {
                "Its text could be read, but BioMCP could not find where that section starts and ends."
            };
            format!(
                "Text in {section} on or before {name}; it may first appear earlier. BioMCP could not read \
                 the {section} section of {}. {why} The label PDF link is in read.",
                older.join(", ")
            )
        }
        None => {
            let section = body
                .first
                .as_ref()
                .and_then(|first| first.section)
                .unwrap_or(LabelHistorySection::WarningsAndCautions);
            format!(
                "Text in {section} on or before {name}; it may first appear earlier. BioMCP could not bound \
                 every supported section of {}. The label PDF link is in read.",
                older.join(", ")
            )
        }
    }
}

fn page_scope(search: &Search<'_, '_>, from: usize) -> String {
    let count = search.versions.len();
    let window = if search.windowed {
        " in the decision window"
    } else {
        ""
    };
    let first = from + 1;
    match search.opened.keys().next_back() {
        Some(&last) if last == from => format!("version {first} of {count}{window}"),
        Some(&last) => format!("versions {first}–{} of {count}{window}", last + 1),
        None => format!("no versions opened from version {first} of {count}{window}"),
    }
}

fn page_answer(body: &DrugLabelHistory, scope: &str) -> String {
    if let Some(first) = &body.first {
        let name = named(&first.version);
        let section = body
            .section
            .or(first.section)
            .unwrap_or(LabelHistorySection::WarningsAndCautions);
        return format!(
            "On this page ({scope}), the earliest confirmed match in {section} is {name}."
        );
    }
    let unread = body
        .read
        .iter()
        .filter(|version| !version.state.read())
        .count();
    let area = body
        .section
        .map_or_else(|| "any supported section".to_owned(), |s| s.to_string());
    if unread == 0 {
        format!("On this page ({scope}), no matching {area} text was found.")
    } else {
        format!(
            "On this page ({scope}), no matching {area} text was confirmed. Unread versions: {unread}."
        )
    }
}

fn method(path: Path, search: &Search<'_, '_>) -> String {
    let count = search.versions.len();
    let read = search.opened.len();
    let strategy = match path {
        Path::Halved(false) => "Halved and sampled earlier labels.".to_owned(),
        Path::Halved(true) => {
            "Halved, sampled earlier labels and halved toward an earlier match.".to_owned()
        }
        Path::Present => "Read from both ends.".to_owned(),
        Path::Absent => "Read from both ends and sampled between them.".to_owned(),
        Path::Returned => {
            "Read from both ends, sampled between them and halved toward a match.".to_owned()
        }
        Path::Removed => "Read from both ends, then in order.".to_owned(),
        Path::Every(from) => format!("Read in order: {}.", page_scope(search, from)),
        Path::Unreadable => "Looked for readable labels.".to_owned(),
    };
    let assumption = if matches!(path, Path::Halved(_) | Path::Returned) {
        " Halving assumes text stays once added."
    } else {
        ""
    };
    let limit = search.limit;
    format!("{strategy} {read}/{count} opened (limit {limit}).{assumption}")
}

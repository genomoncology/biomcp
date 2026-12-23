//! Say in one plain sentence whether the label that was read has a boxed warning (1635).
//!
//! A clinician may read this sentence, so it speaks only about that label, never about the drug,
//! whose other labels may differ; when a name opened the label, it says they were not checked
//! (1660). It says it can't tell when the label was not read in full or its text has no named
//! sections.
use crate::Outcome;
use biomcp_adapters::openfda_label as source;
use biomcp_fetch::RequestError;
use biomcp_types::{DrugGet, DrugHeader, ReplyData, Section};

const HEADING: &str = "boxed_warning";
/// Fields that hold a label's text without saying what it is about. A label with only these may
/// print a boxed warning that openFDA does not mark as one.
const UNNAMED: [&str; 4] = [
    "package_label_principal_display_panel",
    "spl_indexing_data_elements",
    "spl_product_data_elements",
    "spl_unclassified_section",
];

/// Add the sentence to a reply that lists the label's sections or was asked for the boxed warning
/// and has no text to show for it.
pub(super) fn state(
    query: &DrugGet,
    record: &source::Record,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let ReplyData::DrugLabel {
        body: Some(body), ..
    } = &mut out.body
    else {
        return Ok(());
    };
    if !asked(query) || !matches!(body.label, Section::Empty { .. }) {
        return Ok(());
    }
    body.boxed_warning_notice = Some(
        sentence(record, &body.identity)
            .parse()
            .map_err(|_| biomcp_fetch::bad_reply(record.source(), Some(200)))?,
    );
    Ok(())
}

/// When a name opened a label that shows no boxed warning section and no section was asked, add
/// how many other labels under the name were not checked and the command that checks them. It
/// runs on the finished reply, so the command holds the name typed even when that name opened
/// another's label, as Glucophage opens metformin's. A read of the section itself says in `hint`
/// what the other labels carry. The count is whole: a name lookup reads every page or fails.
pub(crate) fn others_unchecked(query: &DrugGet, out: &mut Outcome) {
    let ReplyData::DrugLabel {
        body: Some(body), ..
    } = &mut out.body
    else {
        return;
    };
    let (Some(notice), Some(resolution)) =
        (&body.boxed_warning_notice, &body.identity.name_resolution)
    else {
        return;
    };
    let others = resolution.total.saturating_sub(1);
    let carries = body.outline.sections.iter().any(|s| s.as_str() == HEADING);
    if others == 0 || carries || query.label_section().is_some() {
        return;
    }
    let (s, them) = if others == 1 {
        ("", "it")
    } else {
        ("s", "them")
    };
    let added = format!(
        "{notice} BioMCP did not check the {others} other label{s} under this name. Check {them} with: get drug {} label --label-section {HEADING}",
        command_word(query.input().as_str())
    );
    // A sentence that cannot form reply text leaves the notice about the label read.
    body.boxed_warning_notice = match added.parse() {
        Ok(added) => Some(added),
        Err(_) => body.boxed_warning_notice.take(),
    };
}

/// A typed name as one word of a printed command, in double quotes when a shell would split or
/// expand it.
fn command_word(name: &str) -> String {
    if name
        .chars()
        .all(|c| c.is_alphanumeric() || "-_./:+@%".contains(c))
    {
        return name.to_owned();
    }
    let mut quoted = String::from("\"");
    for c in name.chars() {
        if matches!(c, '"' | '\\' | '$' | '`') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    quoted
}

/// Whether the query lists the label's sections or names the boxed warning.
fn asked(query: &DrugGet) -> bool {
    match query.label_section() {
        None => query.label_find().is_empty(),
        Some(section) => {
            let field = section.as_str().split(':').next().unwrap_or_default();
            biomcp_types::openfda_label_field(field.trim()) == Some(HEADING)
        }
    }
}

fn sentence(record: &source::Record, identity: &DrugHeader) -> String {
    if record.has_heading(HEADING) {
        return format!(
            "This label has a boxed warning section. Read it with: get drug {} label --source openfda-label --label-section {HEADING}",
            identity.id
        );
    }
    let label = named(identity);
    let unread = if !read_in_full(record) {
        "part of the label could not be read"
    } else if !has_named_sections(record) {
        "its text has no named sections"
    } else {
        // Some labels print the warning under another heading. BioMCP doesn't search for it there,
        // because it doesn't guess meaning from text.
        return format!(
            "{label} has no boxed warning section, but it may print the warning under another heading, such as Warnings."
        )
        .replacen("this", "This", 1);
    };
    format!("This reply can't tell whether {label} has a boxed warning: {unread}.")
}

/// Whether every section the source sent was accepted.
fn read_in_full(record: &source::Record) -> bool {
    !record
        .problems()
        .iter()
        .any(|problem| source::HEADINGS.contains(&&*problem.field))
}

fn has_named_sections(record: &source::Record) -> bool {
    source::HEADINGS.iter().any(|heading| {
        !UNNAMED.contains(&heading.trim_end_matches("_table")) && record.has_heading(heading)
    })
}

/// The label by brand (or generic) name and version, or by set ID when it has no name.
fn named(identity: &DrugHeader) -> String {
    let name = identity
        .name
        .as_ref()
        .map_or_else(|| format!("set {}", identity.id), ToString::to_string);
    match &identity.version {
        Some(version) => format!("this label ({name}, version {version})"),
        None => format!("this label ({name})"),
    }
}

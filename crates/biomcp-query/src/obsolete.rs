//! The reply for a record its publisher marks obsolete: `partial`, a notice on the source that says
//! so, and a step to each replacement a source field states. Disease, phenotype and trial routes share it.
use crate::{Outcome, next::Step, status};
use biomcp_adapters::monarch;
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{Source, SourceNotice};
use std::fmt::Display;

/// The notice for a record that carries its own replacement field.
pub(crate) fn stated(publisher: &str, id: &dyn Display, replacements: &[impl Display]) -> String {
    let names = names(replacements);
    if names.is_empty() {
        format!("{publisher} marks {id} obsolete and names no replacement.")
    } else {
        format!("{publisher} marks {id} obsolete and names {names} as its replacement.")
    }
}

/// The notice when `authority`, not the publisher that marks the record obsolete, states the replacement.
pub(crate) fn asked(
    publisher: &str,
    id: &dyn Display,
    authority: &str,
    replacements: &[impl Display],
) -> String {
    let names = names(replacements);
    if names.is_empty() {
        format!("{publisher} marks {id} obsolete. No replacement was available.")
    } else {
        format!("{publisher} marks {id} obsolete. {authority} names {names} as its replacement.")
    }
}

/// Mark the reply partial, add the notice to `source`, and offer each step once.
pub(crate) fn reply(
    out: &mut Outcome,
    source: Source,
    message: String,
    steps: impl IntoIterator<Item = Step>,
) {
    notice(out, source, message);
    for step in steps {
        if !out.next.contains(&step) {
            out.next.push(step);
        }
    }
    status::item(out, true, false, true);
}

/// Add guidance to the latest report from `source`.
pub(crate) fn notice(out: &mut Outcome, source: Source, message: String) {
    if let Some(report) = out
        .sources
        .iter_mut()
        .rev()
        .find(|report| report.source == source)
    {
        report.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }
}

pub(crate) const MONARCH_UNCHECKED: &str = "Monarch entity retirement wasn't checked.";

/// A positive page can still be returned when its entity card is unavailable.
pub(crate) fn monarch_retirement(
    leg: &Leg<'_>,
    id: &str,
    page: &Result<monarch::Page, RequestError>,
) -> Result<Option<bool>, RequestError> {
    let total = page.as_ref().map_err(|error| *error)?.total;
    let entity = leg.sibling(&monarch::SPEC);
    let result = monarch::deprecated(&entity, id);
    let stale = entity.finish().stale;
    match result {
        Ok(retired) => Ok((!stale).then_some(retired)),
        Err(_) if total > 0 => Ok(None),
        Err(error) => Err(error),
    }
}

fn names(ids: &[impl Display]) -> String {
    ids.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

//! Stepwise native discovery for a typed label name: application number, brand/generic names,
//! indication text, then free label text, preserving untagged rows under `--application-type`.
use super::{ScopedPage, candidates, literal, names, with_untagged};
use biodata::{DrugId, Text};
use biomcp_fetch::{Leg, RequestError};

#[derive(Clone, Copy)]
struct Scope<'a> {
    confirmed: Option<&'a str>,
    untagged: Option<&'a str>,
}

impl Scope<'_> {
    fn confirmed_selector(self, selector: &str) -> String {
        match self.confirmed {
            Some(scope) => format!("({selector}) AND {scope}"),
            None => selector.to_owned(),
        }
    }

    fn untagged_selector(self, selector: &str) -> Option<String> {
        self.untagged
            .map(|scope| format!("({selector}) AND {scope}"))
    }
}

pub(super) fn discover(
    leg: &Leg<'_>,
    name: &Text,
    limit: u32,
    offset: u32,
    free_text: &mut Option<Text>,
    indication: Option<&str>,
    untagged: Option<&str>,
) -> Result<ScopedPage, RequestError> {
    if !(1..=50).contains(&limit) {
        return Err(biomcp_fetch::bad_reply(
            biomcp_types::Source::OpenfdaLabel,
            Some(200),
        ));
    }
    let scope = Scope {
        confirmed: indication,
        untagged,
    };
    if name
        .as_str()
        .parse::<DrugId>()
        .is_ok_and(|id| biomcp_types::DrugSource::Drugsfda.accepts(&id))
    {
        let selector = scope.confirmed_selector(&format!(
            "openfda.application_number.exact:{}",
            literal(name.as_str())
        ));
        return candidates(leg, &selector, limit, offset).map(ScopedPage::confirmed);
    }
    let found = by_names(leg, name.as_str(), scope, limit, offset)?;
    // Select by native total so exhausted pages never broaden the query.
    if found.page.window.total().is_some_and(|total| total > 0) {
        return Ok(found);
    }
    let indication_base = format!("indications_and_usage:{}", literal(name.as_str()));
    let found = by_selector(leg, &indication_base, scope, limit, offset)?;
    if found.page.window.total().is_some_and(|total| total > 0) {
        *free_text = Some(parse_selector(&scope.confirmed_selector(&indication_base))?);
        return Ok(found);
    }
    let text_base = literal(name.as_str());
    *free_text = Some(parse_selector(&scope.confirmed_selector(&text_base))?);
    // The publisher searched label text, so a matching passage need not name
    // this product. Preserve its candidates and mark exact name matches separately.
    by_selector(leg, &text_base, scope, limit, offset)
}

fn by_names(
    leg: &Leg<'_>,
    name: &str,
    scope: Scope<'_>,
    limit: u32,
    offset: u32,
) -> Result<ScopedPage, RequestError> {
    let exact = names::exact(name);
    let words = {
        let name = literal(name);
        format!("openfda.brand_name:{name} OR openfda.generic_name:{name}")
    };
    let confirmed_exact = scope.confirmed_selector(&exact);
    let confirmed_words = scope.confirmed_selector(&words);
    match (
        scope.untagged_selector(&exact),
        scope.untagged_selector(&words),
    ) {
        (Some(untagged_exact), Some(untagged_words)) => with_untagged(
            limit,
            offset,
            |l, o| names::union(leg, &confirmed_exact, &confirmed_words, l, o),
            |l, o| names::union(leg, &untagged_exact, &untagged_words, l, o),
        ),
        _ => names::union(leg, &confirmed_exact, &confirmed_words, limit, offset)
            .map(ScopedPage::confirmed),
    }
}

fn by_selector(
    leg: &Leg<'_>,
    base: &str,
    scope: Scope<'_>,
    limit: u32,
    offset: u32,
) -> Result<ScopedPage, RequestError> {
    let confirmed = scope.confirmed_selector(base);
    match scope.untagged_selector(base) {
        Some(untagged) => with_untagged(
            limit,
            offset,
            |l, o| candidates(leg, &confirmed, l, o),
            |l, o| candidates(leg, &untagged, l, o),
        ),
        None => candidates(leg, &confirmed, limit, offset).map(ScopedPage::confirmed),
    }
}

fn parse_selector(selector: &str) -> Result<Text, RequestError> {
    selector
        .parse()
        .map_err(|_| biomcp_fetch::bad_reply(biomcp_types::Source::OpenfdaLabel, Some(200)))
}

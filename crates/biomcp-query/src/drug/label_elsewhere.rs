//! Say when the label a name chose is not the whole answer: a name that matched brands only by
//! prefix, or an asked section the chosen label lacks while other labels under the same
//! name carry it. Then the section asked for helps choose: minoxidil's oral tablets carry a boxed
//! warning and its topical labels do not, so a get that asks for it reads a tablet's label.
use super::label_carriers::{ordered_headers, product_summary, routes, same_application, search};
use super::label_choice;
use super::resolve::{Rank, within};
use crate::{Ctx, Outcome, status};
use biomcp_fetch::Deadline;
use biomcp_types::{
    DrugGet, DrugHeader, DrugSource, ReplyData, Request, Section, Source, SourceNotice,
    SourceOutcome, Status, StepKind,
};

/// How many other named products are checked and named in the carrying notice.
const CHECKED_PRODUCTS: usize = 5;

/// What the labels that share a name say about a section the usual label lacks (1665).
pub(super) struct Elsewhere {
    heading: &'static str,
    carriers: Carriers,
    notices: Vec<SourceNotice>,
    /// The place, among the labels of the name, of the one read because it has the section.
    opened: Option<usize>,
}

/// What the search for labels that carry the section found.
enum Carriers {
    /// The search failed or refused a label.
    Unread,
    /// The usual label carries the heading; what it lacks is the asked subsection.
    Usual,
    /// The labels that carry the section, in rank order.
    Labels(Vec<(Rank, DrugHeader)>),
}

impl Elsewhere {
    /// The labels of the name with the one that was opened first.
    pub(super) fn ordered(&self, candidates: &[(Rank, DrugHeader)]) -> Vec<(Rank, DrugHeader)> {
        let mut ordered = candidates.to_vec();
        if let Some(head) = self.opened.and_then(|at| ordered.get_mut(..=at)) {
            head.rotate_right(1);
        }
        ordered
    }
}

/// Whether a query asks for a section, which can change which label of a name opens. Such a read
/// leaves DailyMed's currency check to [`open`], which makes it once, for the label that opens.
pub(super) fn asks(queries: &[DrugGet]) -> bool {
    queries
        .iter()
        .any(|query| query.source() == DrugSource::OpenfdaLabel && asked(query).is_some())
}

/// Let the section asked for choose the label: when the label the rule chose lacks it and
/// others under the name carry it, read the first that does, in the rule's own order. The usual
/// label stays when the search or that read fails. `unchecked` says the reads of the usual label
/// left out DailyMed's currency check; the one check then goes to the label that opens.
pub(super) fn open(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    queries: &[DrugGet],
    candidates: &[(Rank, DrugHeader)],
    parts: &mut [Outcome],
    unchecked: bool,
) -> Vec<Option<Elsewhere>> {
    if !asks(queries) {
        return Vec::new();
    }
    let found = queries
        .iter()
        .zip(parts.iter_mut())
        .map(|(query, out)| {
            let mut elsewhere =
                elsewhere(&within(cx, deadline.remaining()), query, candidates, out)?;
            if let Carriers::Labels(found) = &elsewhere.carriers
                && let Some((at, (_, header))) = candidates
                    .iter()
                    .enumerate()
                    .find(|(_, (_, header))| found.iter().any(|(_, label)| label.id == header.id))
                && let Some(read) = carrier(&within(cx, deadline.remaining()), query, header, out)
            {
                *out = read;
                if !unchecked {
                    super::openfda_label::unchecked(out);
                }
                elsewhere.opened = Some(at);
            }
            Some(elsewhere)
        })
        .collect();
    if unchecked {
        super::openfda_label::check_current(&within(cx, deadline.remaining()), queries, parts);
    }
    found
}

/// Read a label that carries the section; none when the read gave no text for it.
fn carrier(
    cx: &Ctx<'_>,
    query: &DrugGet,
    header: &DrugHeader,
    out: &mut Outcome,
) -> Option<Outcome> {
    let read = crate::next::checked(
        super::selected_as(cx, std::slice::from_ref(query), &header.id, false),
        Source::OpenfdaLabel,
        &mut out.problems,
    )?
    .pop()?;
    matches!(&read.body, ReplyData::DrugLabel { body: Some(body), .. }
        if matches!(body.label, Section::Data { .. }))
    .then_some(read)
}

/// Settle a label read chosen by name, after the read.
pub(super) fn settle(
    cx: &Ctx<'_>,
    query: &DrugGet,
    candidates: &[(Rank, DrugHeader)],
    elsewhere: Option<&Elsewhere>,
    out: &mut Outcome,
) {
    choice(candidates, out);
    // A label found by brand prefix is another product's label (Glucotrol XL for Glucotrol).
    if label_choice::prefixed(candidates).is_some() {
        partial(
            out,
            biodata::text!("/result/identity/name_resolution/reason"),
        );
    }
    if let Some(elsewhere) = elsewhere {
        report(cx, query, candidates, elsewhere, out);
    }
}

/// Mark the reply partial when the labels left belong to several applications, when labels
/// of one application tie on every step, when the reference step could not be read, or when
/// only repackaged copies of one application were found; the reason or a notice says which.
fn choice(candidates: &[(Rank, DrugHeader)], out: &mut Outcome) {
    let unchecked = candidates
        .first()
        .is_some_and(|((_, reference, ..), _)| *reference == label_choice::UNCHECKED);
    let unsettled =
        label_choice::analyse(candidates).is_some_and(|a| a.products.len() > 1 || a.newest > 1);
    // Copies alone after the recovery: no original packager's label was confirmed or read.
    let copies = label_choice::repackaged_application(candidates).is_some();
    if !unsettled && !unchecked && !copies {
        return;
    }
    if out.status() == Status::Complete {
        status::item(out, true, false, true);
    }
    // A lone copy has no reason to state, so its gap is the choice itself.
    let at = if candidates.len() == 1 {
        biodata::text!("/result/identity/name_resolution")
    } else {
        biodata::text!("/result/identity/name_resolution/reason")
    };
    status::missing(out, at, Source::OpenfdaLabel, None);
}

fn partial(out: &mut Outcome, at: biodata::Text) {
    if out.status() == Status::Complete {
        status::item(out, true, false, true);
    }
    status::missing(out, at, Source::OpenfdaLabel, None);
}

/// The native heading a label read asked for, without any subsection.
fn asked(query: &DrugGet) -> Option<&'static str> {
    let asked = query.label_section()?.as_str();
    let field = asked
        .split_once(':')
        .map_or(asked, |(field, _)| field.trim());
    biomcp_types::openfda_label_field(field)
}

/// When the chosen label came back without the asked section and other labels share the
/// name, find those that carry it with one more name search, narrowed to the section.
fn elsewhere(
    cx: &Ctx<'_>,
    query: &DrugGet,
    candidates: &[(Rank, DrugHeader)],
    out: &Outcome,
) -> Option<Elsewhere> {
    let heading = asked(query)?;
    let chosen = match &out.body {
        ReplyData::DrugLabel {
            body: Some(body), ..
        } if matches!(body.label, Section::Empty { .. }) => &body.identity.id,
        _ => return None,
    };
    if candidates.len() < 2 {
        return None;
    }
    let prefix = label_choice::prefixed(candidates).is_some();
    let (found, notices) = search(cx, query, heading, prefix);
    let carriers = match found {
        None => Carriers::Unread,
        Some(found) if found.iter().any(|(_, header)| header.id == *chosen) => Carriers::Usual,
        Some(mut found) => {
            if !prefix {
                label_choice::generic_name(&mut found);
            }
            label_choice::unmark(&mut found);
            found.sort_by(|a, b| a.0.cmp(&b.0));
            let mut seen = std::collections::BTreeSet::new();
            found.retain(|(_, header)| seen.insert(header.id.to_string()));
            Carriers::Labels(found)
        }
    };
    Some(Elsewhere {
        heading,
        carriers,
        notices,
        opened: None,
    })
}

/// Say on the reply what the other labels carry, and which label the section opened.
fn report(
    cx: &Ctx<'_>,
    query: &DrugGet,
    candidates: &[(Rank, DrugHeader)],
    elsewhere: &Elsewhere,
    out: &mut Outcome,
) {
    let heading = elsewhere.heading;
    let total = candidates.len();
    if let Some(source) = label_source(out) {
        for notice in &elsewhere.notices {
            if !source.notices.contains(notice) {
                source.notices.push(notice.clone());
            }
        }
    }
    let other_products = OtherProducts::from_candidates(candidates);
    let found = match &elsewhere.carriers {
        Carriers::Usual => return,
        Carriers::Unread => {
            let others = total - 1;
            let s = if others == 1 { "" } else { "s" };
            note(
                out,
                &format!(
                    "could not check whether the {others} other label{s} under this name carry a {heading} section"
                ),
            );
            guide(out, other_products.unchecked_notice(others, heading));
            partial(out, biodata::text!("/result/label"));
            return;
        }
        Carriers::Labels(found) if found.is_empty() => {
            note(
                out,
                &format!("none of the {total} labels under this name carries a {heading} section"),
            );
            return;
        }
        Carriers::Labels(found) => found,
    };
    match elsewhere.opened {
        Some(at) => opened(cx, query, elsewhere, candidates, at, found, out),
        None => offer_carriers(cx, query, heading, total, &other_products, found, out),
    }
}

/// Say, before its text, that the section asked for chose this label: how many labels carry it,
/// by route, and which label the name opens otherwise. The other carrying labels follow.
fn opened(
    cx: &Ctx<'_>,
    query: &DrugGet,
    elsewhere: &Elsewhere,
    candidates: &[(Rank, DrugHeader)],
    at: usize,
    found: &[(Rank, DrugHeader)],
    out: &mut Outcome,
) {
    let heading = elsewhere.heading;
    let (Some(usual), Some(this)) = (candidates.first(), candidates.get(at)) else {
        return;
    };
    let others: Vec<(Rank, DrugHeader)> = found
        .iter()
        .filter(|(_, header)| header.id != this.1.id)
        .cloned()
        .collect();
    let mut carrying = OtherProducts::from_candidates(candidates).carrying(found);
    carrying.retain(|product| product.id != this.1.id);
    let ordered = ordered_headers(&carrying, &others);
    let verb = if found.len() == 1 { "carries" } else { "carry" };
    let mut sentence = format!(
        "{} of the {} labels under this name {verb} a {heading} section (by route: {}). The label usually opened, {}, does not, so this is the first that does: {}.",
        found.len(),
        candidates.len(),
        routes(found),
        product_summary(&usual.1),
        product_summary(&this.1),
    );
    if let Some(same) = same_application(usual, this) {
        sentence = format!("{sentence} {same}");
    }
    if !ordered.is_empty() {
        sentence = format!(
            "{sentence} next also reads {} of the others.",
            ordered.len()
        );
        let listed: Vec<String> = ordered.iter().map(|h| product_summary(h)).collect();
        guide(
            out,
            format!(
                "Other labels under this name that carry a {heading} section include: {}.",
                listed.join("; ")
            ),
        );
    }
    lead(out, &sentence);
    if let Some(resolution) = super::resolve::header_name_resolution(out) {
        resolution.reason = label_choice::reason(candidates).map(|usual| {
            format!(
                "the {heading} section asked for chose this label; without a section, this name opens another: {usual}"
            )
            .into()
        });
    }
    let steps = reads(cx, query, ordered, out);
    out.next.extend(steps);
    partial(
        out,
        biodata::text!("/result/identity/name_resolution/reason"),
    );
}

/// The other FDA products named by the label rule, capped at [`CHECKED_PRODUCTS`].
struct OtherProducts<'a> {
    products: Vec<&'a DrugHeader>,
    is_reference: bool,
}

impl<'a> OtherProducts<'a> {
    fn from_candidates(candidates: &'a [(Rank, DrugHeader)]) -> Self {
        let is_reference = candidates
            .first()
            .is_some_and(|((_, reference, ..), _)| *reference == 0);
        let products = label_choice::analyse(candidates)
            .map(|a| {
                a.products
                    .iter()
                    .skip(1)
                    .take(CHECKED_PRODUCTS)
                    .copied()
                    .collect()
            })
            .unwrap_or_default();
        Self {
            products,
            is_reference,
        }
    }

    /// Those of the products among the labels that carry the section.
    fn carrying(&self, found: &[(Rank, DrugHeader)]) -> Vec<&'a DrugHeader> {
        self.products
            .iter()
            .copied()
            .filter(|product| found.iter().any(|(_, header)| header.id == product.id))
            .collect()
    }

    fn unchecked_notice(&self, others: usize, heading: &str) -> String {
        if self.products.is_empty() {
            let s = if others == 1 { "" } else { "s" };
            format!(
                "Could not check whether the {others} other label{s} under this name carry a {heading} section."
            )
        } else if self.is_reference {
            format!(
                "Could not check whether the other FDA reference products under this name carry a {heading} section."
            )
        } else {
            format!(
                "Could not check whether the other FDA products under this name carry a {heading} section."
            )
        }
    }
}

/// Disclose carrying named products, add the hint count, and prepend their read commands to `next`.
fn offer_carriers(
    cx: &Ctx<'_>,
    query: &DrugGet,
    heading: &str,
    total: usize,
    other_products: &OtherProducts<'_>,
    found: &[(Rank, DrugHeader)],
    out: &mut Outcome,
) {
    let carrying_products = other_products.carrying(found);
    if !carrying_products.is_empty() {
        guide(
            out,
            carrying_notice(&carrying_products, other_products.is_reference, heading),
        );
    }
    let ordered = ordered_headers(&carrying_products, found);
    let offered = ordered.len();
    let verb = if found.len() == 1 { "carries" } else { "carry" };
    note(
        out,
        &format!(
            "{} of the {total} labels under this name {verb} a {heading} section; next reads the first {offered} of them",
            found.len()
        ),
    );
    let steps = reads(cx, query, ordered, out);
    out.next.splice(0..0, steps);
    partial(out, biodata::text!("/result/label"));
}

/// The commands that read the section on each label.
fn reads(
    cx: &Ctx<'_>,
    query: &DrugGet,
    labels: Vec<&DrugHeader>,
    out: &mut Outcome,
) -> Vec<crate::next::Step> {
    let mut steps = Vec::with_capacity(labels.len());
    for header in labels {
        if let Some(get) = crate::next::checked(
            query.with_native_id(header.id.clone()),
            Source::OpenfdaLabel,
            &mut out.problems,
        ) {
            steps.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[Source::OpenfdaLabel],
                Request::GetDrug(get),
                cx.fresh,
            ));
        }
    }
    steps
}

/// Notice naming the other FDA products under the name that carry the asked heading.
fn carrying_notice(products: &[&DrugHeader], is_reference: bool, heading: &str) -> String {
    let listed: Vec<String> = products.iter().map(|h| product_summary(h)).collect();
    match (is_reference, products.len()) {
        (true, 1) => format!(
            "Another FDA reference product under this name carries a {heading} section: {}.",
            listed.join("; ")
        ),
        (true, _) => format!(
            "Other FDA reference products under this name carry a {heading} section: {}.",
            listed.join("; ")
        ),
        (false, 1) => format!(
            "Another FDA product under this name carries a {heading} section: {}.",
            listed.join("; ")
        ),
        (false, _) => format!(
            "Other FDA products under this name carry a {heading} section: {}.",
            listed.join("; ")
        ),
    }
}

/// Add a request-guidance notice to the openFDA label source row.
fn guide(out: &mut Outcome, message: String) {
    if let Some(source) = label_source(out) {
        source.guide(message);
    }
}

fn label_source(out: &mut Outcome) -> Option<&mut SourceOutcome> {
    out.sources
        .iter_mut()
        .find(|source| source.source == Source::OpenfdaLabel)
}

/// Add a sentence to the label read's hint.
fn note(out: &mut Outcome, sentence: &str) {
    hint(out, |hint| match hint {
        Some(hint) => format!("{hint}; {sentence}"),
        None => sentence.to_owned(),
    });
}

/// Put a sentence first in the label read's hint, which comes before the text.
fn lead(out: &mut Outcome, sentence: &str) {
    hint(out, |hint| match hint {
        Some(hint) => format!("{sentence} {hint}"),
        None => sentence.to_owned(),
    });
}

fn hint(out: &mut Outcome, write: impl FnOnce(Option<&biodata::Text>) -> String) {
    let ReplyData::DrugLabel {
        body: Some(body), ..
    } = &mut out.body
    else {
        return;
    };
    // A sentence that cannot form reply text leaves the hint as it was; the status and the
    // next reads already carry the finding.
    body.hint = match write(body.hint.as_ref()).parse() {
        Ok(hint) => Some(hint),
        Err(_) => body.hint.take(),
    };
}

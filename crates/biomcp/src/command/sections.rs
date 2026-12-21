//! A drug get that names several sections or label headings runs each as the call for that
//! section alone and answers once: the drug's identity once, then one part per section, each
//! with its own status, paging and next calls.
//! A part that is not a section reply, such as a refused name or heading, answers alone.
use super::{Encoding, Outcome, ResponseMeta};
use biomcp_types::{
    DrugApprovals, DrugCivic, DrugGet, DrugHeader, DrugIndications, DrugInteractions, DrugLabel,
    DrugLabelHistory, DrugRegulatory, DrugSection, DrugSectionBody, DrugSectionPart,
    DrugSectionReply, DrugSections, DrugTargets, DrugXrefs, Envelope, Reply, ReplyBody, ReplyData,
    Request, Status, UsageError,
};
use std::io;

pub(super) enum Collected {
    Sections {
        envelope: Box<Envelope<DrugSections>>,
        local: bool,
    },
    Single {
        request: Box<Request>,
        result: Box<biomcp_query::Outcome>,
    },
}

pub(super) fn collect(
    fetch: &biomcp_fetch::Fetch,
    settings: &crate::config::Settings,
    query: &DrugGet,
    fresh: bool,
    globals: &crate::grammar::Globals,
    encoding: Encoding,
    allow_fresh: bool,
) -> io::Result<Collected> {
    let mut parts = Vec::new();
    let mut identity = None;
    let mut statuses = Vec::new();
    let mut incomplete = Vec::new();
    let mut local = false;
    let batch = !query.label_batch().is_empty();
    let requested = requested(query).map_err(io::Error::other)?;
    for (request, result) in super::run_parts(fetch, &requested, fresh, settings, encoding)? {
        if !sectioned(&result.body) {
            return Ok(Collected::Single {
                request: Box::new(request),
                result: Box::new(result),
            });
        }
        local |= result.local.is_some();
        let input = match &request {
            Request::GetDrug(query) if batch => Some(query.input().clone()),
            _ => None,
        };
        let (mut meta, body) = super::finished(
            fetch,
            &request,
            result,
            fresh,
            globals,
            encoding,
            allow_fresh,
        )?;
        note_clamped_limit(&request, &mut meta);
        let part_index = parts.len();
        parts.push(
            body.visit(Part {
                meta,
                input,
                part_index,
                identity: &mut identity,
                statuses: &mut statuses,
                incomplete: &mut incomplete,
            })
            .ok_or_else(|| io::Error::other("drug section reply"))?,
        );
    }
    let status = biomcp_query::batch_status(statuses.iter().copied());
    // A name echoes as the native ID it resolved to, as a single section's reply does.
    let echoed = identity
        .as_ref()
        .filter(|_| query.is_name())
        .and_then(|identity| query.with_native_id(identity.id.clone()).ok())
        .unwrap_or_else(|| query.clone());
    let body = DrugSections {
        identity,
        parts: parts.into(),
    };
    let mut envelope = Envelope::new(status, echoed, Some(body));
    if batch && status != Status::Absent {
        // Headings for one set share its identity read, and each set is named once.
        for (request, part_status) in requested.iter().zip(statuses) {
            if part_status == Status::Absent && !envelope.absent.contains(request.input()) {
                envelope.absent.push(request.input().clone());
            }
        }
    }
    crate::incomplete::settle(&mut envelope, incomplete);
    Ok(Collected::Sections {
        envelope: Box::new(envelope),
        local,
    })
}

pub(super) fn run(
    fetch: &biomcp_fetch::Fetch,
    settings: &crate::config::Settings,
    query: &DrugGet,
    fresh: bool,
    globals: &crate::grammar::Globals,
    encoding: Encoding,
    allow_fresh: bool,
) -> io::Result<Outcome> {
    match collect(
        fetch,
        settings,
        query,
        fresh,
        globals,
        encoding,
        allow_fresh,
    )? {
        Collected::Single { request, result } => super::response(
            fetch,
            *request,
            *result,
            fresh,
            globals,
            encoding,
            allow_fresh,
        ),
        Collected::Sections { envelope, local } => {
            let envelope = *envelope;
            let exit = if local {
                crate::exit::Status::Local
            } else {
                crate::exit::Status::from(envelope.status)
            };
            encode_sections(envelope, query, globals, encoding, exit)
        }
    }
}

/// Apply any chosen `--fields` to the multi-section reply before encoding.
fn encode_sections(
    mut envelope: Envelope<DrugSections>,
    query: &DrugGet,
    globals: &crate::grammar::Globals,
    encoding: Encoding,
    exit: crate::exit::Status,
) -> io::Result<Outcome> {
    let Some(fields) =
        crate::fields::Chosen::new(&Request::GetDrug(query.clone()), &globals.fields)
    else {
        return encoding.encode(envelope, exit);
    };
    envelope.fields.clone_from(&fields.names);
    let mut value = serde_json::to_value(envelope)?;
    crate::fields::project(&mut value, &fields)?;
    encoding.encode(value, exit)
}

/// Tell the caller when a mixed-section call clamped a lower-cap section's limit.
fn note_clamped_limit(request: &Request, meta: &mut ResponseMeta) {
    if let Request::GetDrug(part_query) = request
        && let (Some(asked), Some(cap)) =
            (part_query.asked_section_limit(), part_query.section_limit())
        && asked > cap
        && let Some(section) = part_query.sections().first().copied()
        && section != DrugSection::LabelHistory
        && let Some(source) = meta.sources.first_mut()
    {
        source.guide(format!(
            "--section-limit {asked} was reduced to {cap} for {section}."
        ));
    }
}

/// Expand known SPL sets in caller order, retaining the same heading selection for each.
fn requested(query: &DrugGet) -> Result<Vec<DrugGet>, biomcp_types::QueryInvalid> {
    let parts = query.parts()?;
    if query.label_batch().is_empty() {
        return Ok(parts);
    }
    query
        .label_batch()
        .iter()
        .flat_map(|id| parts.iter().map(|part| part.with_native_id(id.clone())))
        .collect()
}

fn sectioned(body: &ReplyData) -> bool {
    matches!(
        body,
        ReplyData::DrugCard { body: None, .. }
            | ReplyData::DrugXrefs { .. }
            | ReplyData::DrugTargets { .. }
            | ReplyData::DrugIndications { .. }
            | ReplyData::DrugCivic { .. }
            | ReplyData::DrugLabel { .. }
            | ReplyData::DrugLabelHistory { .. }
            | ReplyData::DrugApprovals { .. }
            | ReplyData::DrugRegulatory { .. }
            | ReplyData::DrugInteractions { .. }
    )
}

/// Build one part from a drug section reply. The first identity found becomes the reply's;
/// a part states its own identity only when it differs.
struct Part<'a> {
    meta: ResponseMeta,
    input: Option<biodata::Text>,
    part_index: usize,
    identity: &'a mut Option<DrugHeader>,
    /// Each part's status after the envelope owner settled it.
    statuses: &'a mut Vec<Status>,
    /// Each part's incomplete pointers, re-rooted under `/result/parts/{part_index}/reply`.
    incomplete: &'a mut Vec<biomcp_types::Incomplete>,
}
impl Part<'_> {
    fn wrap<B, P>(
        self,
        query: DrugGet,
        body: Option<B>,
        variant: fn(Box<DrugSectionReply<P>>) -> DrugSectionPart,
    ) -> Option<DrugSectionPart>
    where
        B: ReplyBody<Query = DrugGet> + DrugSectionBody<Part = P>,
    {
        let envelope = self.meta.envelope(query.clone(), body);
        self.statuses.push(envelope.status);
        let (identity, result) = match envelope.result.map(|body| body.split(&query)) {
            Some((identity, part)) => (Some(identity), Some(part)),
            None => (None, None),
        };
        let identity = match (identity, self.identity.as_ref()) {
            (Some(identity), None) => {
                *self.identity = Some(identity);
                None
            }
            (Some(identity), Some(top)) if identity == *top => None,
            (identity, _) => identity,
        };
        let part_identity = identity.is_some();
        for mut item in envelope.incomplete {
            if let Some(rerooted) =
                reroot_incomplete(item.at.as_str(), self.part_index, part_identity)
                && let Ok(at) = rerooted.parse()
            {
                item.at = at;
                self.incomplete.push(item);
            }
        }
        Some(variant(Box::new(DrugSectionReply {
            input: self.input,
            status: envelope.status,
            local_error: envelope.local_error,
            identity,
            result,
            page: envelope.page,
            sources: envelope.sources,
            problems: envelope.problems,
            next: envelope.next,
        })))
    }
}
impl Reply for Part<'_> {
    type Output = Option<DrugSectionPart>;
    fn reply<B: ReplyBody>(self, _: B::Query, _: Option<B>) -> Self::Output {
        None
    }
    fn usage(self, _: UsageError) -> Self::Output {
        None
    }
    fn pool(self, _: bool) -> Self::Output {
        None
    }
    /// A record that was not found answers with an identity card and no body; the part
    /// keeps the section it asked for.
    fn drug_card(self, query: DrugGet, body: Option<biomcp_types::DrugCard>) -> Self::Output {
        if body.is_some() {
            return None;
        }
        match query.sections().first()? {
            DrugSection::Xrefs => self.wrap::<DrugXrefs, _>(query, None, DrugSectionPart::Xrefs),
            DrugSection::Targets => {
                self.wrap::<DrugTargets, _>(query, None, DrugSectionPart::Targets)
            }
            DrugSection::Indications => {
                self.wrap::<DrugIndications, _>(query, None, DrugSectionPart::Indications)
            }
            DrugSection::Civic => self.wrap::<DrugCivic, _>(query, None, DrugSectionPart::Civic),
            DrugSection::Label => self.wrap::<DrugLabel, _>(query, None, DrugSectionPart::Label),
            DrugSection::Approvals => {
                self.wrap::<DrugApprovals, _>(query, None, DrugSectionPart::Approvals)
            }
            DrugSection::Regulatory => {
                self.wrap::<DrugRegulatory, _>(query, None, DrugSectionPart::Regulatory)
            }
            DrugSection::Interactions => {
                self.wrap::<DrugInteractions, _>(query, None, DrugSectionPart::Interactions)
            }
            // The markets section is its own request; a drug get never carries it.
            DrugSection::Markets => None,
            // The WHO eEML serves only this section, so it never shares a reply with another.
            DrugSection::EssentialMedicines => None,
            DrugSection::LabelHistory => {
                self.wrap::<DrugLabelHistory, _>(query, None, DrugSectionPart::LabelHistory)
            }
        }
    }
    fn drug_xrefs(self, query: DrugGet, body: Option<DrugXrefs>) -> Self::Output {
        self.wrap(query, body, DrugSectionPart::Xrefs)
    }
    fn drug_targets(self, query: DrugGet, body: Option<DrugTargets>) -> Self::Output {
        self.wrap(query, body, DrugSectionPart::Targets)
    }
    fn drug_indications(self, query: DrugGet, body: Option<DrugIndications>) -> Self::Output {
        self.wrap(query, body, DrugSectionPart::Indications)
    }
    fn drug_civic(self, query: DrugGet, body: Option<DrugCivic>) -> Self::Output {
        self.wrap(query, body, DrugSectionPart::Civic)
    }
    fn drug_label(self, query: DrugGet, body: Option<DrugLabel>) -> Self::Output {
        self.wrap(query, body, DrugSectionPart::Label)
    }
    fn drug_label_history(self, query: DrugGet, body: Option<DrugLabelHistory>) -> Self::Output {
        self.wrap(query, body, DrugSectionPart::LabelHistory)
    }
    fn drug_approvals(self, query: DrugGet, body: Option<DrugApprovals>) -> Self::Output {
        self.wrap(query, body, DrugSectionPart::Approvals)
    }
    fn drug_regulatory(self, query: DrugGet, body: Option<DrugRegulatory>) -> Self::Output {
        self.wrap(query, body, DrugSectionPart::Regulatory)
    }
    fn drug_interactions(self, query: DrugGet, body: Option<DrugInteractions>) -> Self::Output {
        self.wrap(query, body, DrugSectionPart::Interactions)
    }
}

/// Re-root one part's incomplete JSON pointer into the multi-section envelope: hoisted identity
/// pointers stay at `/result/identity...`, distinct per-part identities move under
/// `/result/parts/{part_index}/reply/identity...`, `/query...` stays at the envelope root, and
/// all other part pointers move under `/result/parts/{part_index}/reply`.
fn reroot_incomplete(at: &str, part_index: usize, part_identity: bool) -> Option<String> {
    if !at.starts_with('/') {
        return None;
    }
    let prefix = format!("/result/parts/{part_index}/reply");
    if at == "/result/identity" || at.starts_with("/result/identity/") {
        return Some(if part_identity {
            format!("{prefix}{}", &at["/result".len()..])
        } else {
            at.to_owned()
        });
    }
    if at == "/query" || at.starts_with("/query/") {
        return Some(at.to_owned());
    }
    Some(format!("{prefix}{at}"))
}

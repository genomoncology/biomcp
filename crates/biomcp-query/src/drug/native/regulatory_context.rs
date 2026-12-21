//! Read independent FDA application facts for an Open Targets drug name.
use crate::{Ctx, Outcome, status};
use biomcp_adapters::{drugsfda, received_date};
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    DrugApprovals, DrugGet, DrugRecords, DrugRegulatoryContext, ReplyData, Section, Source,
    SourceNotice,
};
const NOTICE: &str = concat!(
    "FDA application events are matched by drug name only. ",
    "Indications are not linked to the Open Targets phase facts. ",
    "Neither source is labeled as superseding the other; unknown source dates remain unknown."
);

pub(super) fn attach(cx: &Ctx<'_>, query: &DrugGet, deadline: Deadline<'_>, out: &mut Outcome) {
    let ReplyData::DrugRegulatory {
        body: Some(body), ..
    } = &out.body
    else {
        return;
    };
    let Some(name) = body.identity.name.clone() else {
        return;
    };
    let limit = query.section_limit().unwrap_or(10);
    let leg = cx.fetch.leg(&drugsfda::SPEC, deadline).fresh(cx.fresh);
    // The opened record's own name is the resolver's name for the drug.
    let names = crate::drug::search_names::stated(vec![name.clone()]);
    let reply = drugsfda::search(
        &leg,
        names.first(),
        None,
        limit,
        query.section_offset().unwrap_or(0),
        drugsfda::Order::default(),
    );
    let error = reply.as_ref().err().copied();
    let mut source = status::source(Source::Drugsfda, leg.finish(), error);
    source.notices.push(SourceNotice::RequestGuidance {
        data_date: None,
        message: NOTICE.into(),
        retry_after_seconds: None,
    });
    let result = reply.and_then(|page| {
        source.count = Some(page.total);
        source.retrieved_count = Some(page.records.len() as u32);
        out.problems.extend(page.problems.iter().cloned());
        out.include_refusals(page.refusals);
        context(page, &name, limit)
    });
    let regulatory_context = match result {
        Ok(data) => Section::Data {
            source: Source::Drugsfda,
            data,
        },
        Err(error) => {
            out.local = out.local.or_else(|| status::local(error));
            Section::unavailable(
                Source::Drugsfda,
                status::reason(error).unwrap_or(biomcp_types::Reason::Unavailable),
            )
        }
    };
    if let ReplyData::DrugRegulatory {
        body: Some(body), ..
    } = &mut out.body
    {
        body.part.regulatory_context = Some(regulatory_context);
    }
    out.sources.push(source);
    status::item(out, true, false, false);
}
fn context(
    page: drugsfda::Page,
    name: &biodata::Text,
    limit: u32,
) -> Result<DrugRegulatoryContext, RequestError> {
    let mut remaining = limit;
    let mut applications = Vec::new();
    for row in &page.records {
        if row.name_rank(name.as_str()).is_none() {
            continue;
        }
        let (records, _) = row.submissions((None, None), 0, remaining)?;
        remaining = remaining.saturating_sub(records.len() as u32);
        let total = row.submission_count() as u64;
        let truncated = (records.len() as u64) < total;
        applications.push(DrugApprovals {
            identity: row.header(),
            products: row.products(),
            source_updated: page.updated.map(Into::into),
            order: DrugApprovals::ORDER.into(),
            approvals: Section::Data {
                source: Source::Drugsfda,
                data: DrugRecords {
                    records,
                    offset: 0,
                    total: Some(total),
                    truncated: Some(truncated),
                    release: biodata::SourceRelease::default(),
                    content_revision: None,
                    retrieved: received_date(page.metadata.fetched),
                },
            },
        });
    }
    Ok(DrugRegulatoryContext {
        indications_linked: false,
        notice: NOTICE.into(),
        total_applications: page.total,
        applications: applications.into(),
    })
}

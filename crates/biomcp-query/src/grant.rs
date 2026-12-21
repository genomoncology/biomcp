//! NIH RePORTER project search, paged by RePORTER itself.
use crate::{Ctx, Outcome, status};
use biomcp_adapters::nih_reporter;
use biomcp_types::{GrantPage, GrantSearch, ReplyBody, Request, Source, Status, StepKind};

/// RePORTER refuses an offset past this.
const MAX_OFFSET: u64 = 14_999;

/// Ask RePORTER for one page and offer the next while RePORTER can serve it.
pub(crate) fn search(cx: &Ctx<'_>, query: &GrantSearch) -> Outcome {
    let command = cx
        .fetch
        .source_command_deadline(&nih_reporter::SPEC, cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&nih_reporter::SPEC, deadline).fresh(cx.fresh);
    let reply = nih_reporter::search(&leg, query);
    let error = reply.as_ref().err().copied();
    let mut out = status::empty(GrantPage::into_reply(query.clone(), None));
    out.sources
        .push(status::source(Source::NihReporter, leg.finish(), error));
    match reply {
        Ok((page, problems)) => {
            out.problems = problems;
            publish(&mut out, query, page);
        }
        Err(error) => out.local = status::local(error),
    }
    if out.status() == Status::Failed {
        out.next.push(crate::next::Step::run(
            StepKind::Fresh,
            &[Source::NihReporter],
            Request::SearchGrant(query.clone()),
            true,
        ));
    }
    command.finish(deadline.remaining());
    out
}
fn publish(
    out: &mut Outcome,
    query: &GrantSearch,
    page: biomcp_adapters::NativeWindow<biodata::Grant>,
) {
    out.include_refusals(page.refusals());
    if page.is_short() {
        status::unread(out, biodata::text!("/page"), Source::NihReporter);
    }
    let returned = page.rows.len() as u32;
    out.page = Some(status::page_info(
        query.offset(),
        returned,
        page.total().unwrap_or_default(),
    ));
    status::search(out);
    let next = page.next_offset();
    out.body = (GrantPage {
        hint: biomcp_types::GRANT_HINT.into(),
        items: page.rows.into(),
    })
    .with_query(query.clone());
    if let Some(next) = next.filter(|next| u64::from(*next) <= MAX_OFFSET) {
        out.next.push(crate::next::Step::run(
            StepKind::Page,
            &[Source::NihReporter],
            Request::SearchGrant(query.at_offset(next)),
            false,
        ));
    }
}

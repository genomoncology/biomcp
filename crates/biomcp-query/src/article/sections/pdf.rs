//! Cheap publisher-link sections never download a file.
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::semantic_scholar;
use biomcp_fetch::{Deadline, RequestError, SourceError};
use biomcp_types::ArticleInput;
use biomcp_types::{
    ArticleGet, ArticlePdf, ArticleResolution, ArticleSectionWord, PdfLink, Reason, ReplyData,
    Request, Section, Source, StepKind,
};

pub(super) fn run<'a>(cx: &Ctx<'a>, deadline: &mut Deadline<'a>, out: &mut Outcome) {
    let ReplyData::ArticleCards {
        body: Some(cards), ..
    } = &out.body
    else {
        return;
    };
    let inputs: Vec<_> = cards
        .items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            let Some(ArticleResolution::Resolved { card, .. }) = &item.answer else {
                return None;
            };
            card.identity
                .pmid()
                .map(ArticleInput::Pmid)
                .or_else(|| card.identity.doi().cloned().map(ArticleInput::Doi))
                .map(|input| (index, input))
        })
        .collect();
    let mut fulltext = Vec::new();
    for (index, input) in inputs {
        let section = match load(cx, &input, deadline, out) {
            Ok(section) => section,
            Err(error) => {
                out.local = out.local.or(status::local(error));
                Section::unavailable(
                    Source::SemanticScholar,
                    crate::status::reason(error).unwrap_or(biomcp_types::Reason::Unavailable),
                )
            }
        };
        save_step(&input, &section, out);
        let ReplyData::ArticleCards {
            body: Some(cards), ..
        } = &mut out.body
        else {
            return;
        };
        if let Some(item) = cards.items.get_mut(index) {
            if matches!(section, Section::Unavailable { reason, .. }
                if !matches!(reason, Reason::NotOpen | Reason::NotFound))
            {
                item.status = crate::status::item_status(true, false, true);
                if let Some(open) = open_text(item) {
                    fulltext.push(open);
                }
            }
            if let Some(sections) = &mut item.sections {
                sections.pdf = Some(section);
            }
        }
    }
    fulltext_next(fulltext, out);
    if let ReplyData::ArticleCards {
        body: Some(cards), ..
    } = &out.body
    {
        let state = status::status(cards.items.iter().map(|i| i.status));
        status::get(out, [state].into_iter());
    }
}
fn save_step(input: &ArticleInput, section: &Section<PdfLink>, out: &mut Outcome) {
    let Section::Data { data, .. } = section else {
        return;
    };
    if !download_candidate(input, data.url()) {
        if let Some(source) = out
            .sources
            .iter_mut()
            .find(|s| s.source == Source::SemanticScholar)
        {
            source.guide(SAVE_SCOPE);
        }
        return;
    }
    if out.next.len() >= 5 {
        return;
    }
    let name = ArticlePdf::filename(input);
    if let Some(save) =
        crate::next::checked(Text::new(&name), Source::SemanticScholar, &mut out.problems)
    {
        out.next.push(crate::next::Step::run(
            StepKind::Section,
            &[Source::SemanticScholar],
            Request::ArticlePdf(ArticlePdf {
                input: input.clone(),
                save,
                replace: false,
            }),
            false,
        ));
    }
}

pub(in crate::article) const SAVE_SCOPE: &str = "PDF saves support direct PDF URLs from permitted publishers. \
     Semantic Scholar supplied a link outside that scope.";

/// A provider can label an HTML article page as an open PDF.
pub(in crate::article) fn download_candidate(input: &ArticleInput, url: &str) -> bool {
    use biomcp_adapters::pdf::publisher;
    if matches!(input, ArticleInput::EuropePmc(_))
        || publisher::europepmc(url)
        || semantic_scholar::PUBLISHER.download(url).is_err()
    {
        return false;
    }
    let Some(host) = publisher::host(url) else {
        return false;
    };
    let path = url
        .split_once("://")
        .and_then(|(_, rest)| rest.split_once('/'));
    let path = path
        .map(|(_, path)| path.split(['?', '#']).next().unwrap_or_default())
        .unwrap_or_default()
        .trim_end_matches('/');
    let article_id = match host.as_str() {
        "pmc.ncbi.nlm.nih.gov" => path.strip_prefix("articles/"),
        "www.ncbi.nlm.nih.gov" => path.strip_prefix("pmc/articles/"),
        _ => None,
    };
    article_id.is_none_or(|id| id.parse::<biodata::Pmcid>().is_err())
}

/// A paper with a PMCID or a Europe PMC preprint ID may have open text without
/// Semantic Scholar, unless this reply already holds its `fulltext` section. The
/// step names the paper by PMID, else Europe PMC ID, as `article::next` does; the
/// DOI the PDF lookup used cannot reach a preprint's text.
fn open_text(item: &biomcp_types::ArticleCardItem) -> Option<ArticleInput> {
    let Some(ArticleResolution::Resolved { card, .. }) = &item.answer else {
        return None;
    };
    if card.identity.pmcid().is_none() && card.identity.europepmc_id().is_none()
        || item.sections.as_ref().is_none_or(|s| s.fulltext.is_some())
    {
        return None;
    }
    card.identity.pmid().map(ArticleInput::Pmid).or_else(|| {
        card.identity
            .europepmc_id()
            .cloned()
            .map(ArticleInput::EuropePmc)
    })
}
/// When Semantic Scholar fails, offer one `get article IDS fulltext` step for the
/// papers whose PMC or Europe PMC copy, and its license, may still be readable.
fn fulltext_next(inputs: Vec<ArticleInput>, out: &mut Outcome) {
    if inputs.is_empty() || out.next.len() >= 5 {
        return;
    }
    let mut sources = Vec::new();
    for input in &inputs {
        for source in super::super::next::text_sources(input) {
            if !sources.contains(&source) {
                sources.push(source);
            }
        }
    }
    let Some(query) = crate::next::checked(
        ArticleGet::with_sections(inputs.into(), [ArticleSectionWord::Fulltext].into()),
        Source::SemanticScholar,
        &mut out.problems,
    ) else {
        return;
    };
    out.next.push(crate::next::Step::run(
        StepKind::Section,
        &sources,
        Request::GetArticle(query),
        false,
    ));
}
pub(in crate::article) fn load<'a>(
    cx: &Ctx<'a>,
    input: &ArticleInput,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<Section<PdfLink>, RequestError> {
    let leg = cx
        .fetch
        .leg(&semantic_scholar::SPEC, *deadline)
        .fresh(cx.fresh);
    let started = leg.remaining();
    let result = semantic_scholar::pdf(&leg, input).and_then(|record| {
        if let Some(link) = &record.open_access_pdf {
            let label = link.license.as_ref().map(Text::as_str);
            let license = semantic_scholar::recognized_license(label);
            biomcp_adapters::pmc_oa::permitted(
                &leg,
                Source::SemanticScholar,
                license.unwrap_or(biodata::License::Other),
            )?;
        }
        Ok(record)
    });
    *deadline = super::super::consume(*deadline, started, leg.remaining());
    let missing_link = result.as_ref().is_ok_and(|record| {
        record.problems.is_empty() && record.open_access_pdf.as_ref().is_none_or(closed)
    });
    let mut source = status::source(
        Source::SemanticScholar,
        leg.finish(),
        result.as_ref().err().copied(),
    );
    if missing_link || source.reason == Some(Reason::NotFound) {
        source.set_status(biomcp_types::SourceStatus::Skipped(Some(Reason::NotOpen)));
        source.guide("Semantic Scholar did not supply an open-access PDF link for this article.");
    }
    if let Some(existing) = out
        .sources
        .iter_mut()
        .find(|s| s.source == Source::SemanticScholar)
    {
        status::retain_source_state(existing, &source);
    } else {
        out.sources.push(source);
    }
    let result = match result {
        Err(error) if status::reason(error) == Some(Reason::NotFound) => {
            return Ok(Section::unavailable(
                Source::SemanticScholar,
                Reason::NotOpen,
            ));
        }
        result => result?,
    };
    let malformed = !result.problems.is_empty();
    out.problems.extend(result.problems);
    let Some(link) = result.open_access_pdf.filter(|link| !closed(link)) else {
        if malformed {
            return Err(pdf_error(Reason::BadReply));
        }
        return Ok(Section::unavailable(
            Source::SemanticScholar,
            Reason::NotOpen,
        ));
    };
    let label = link.license.as_ref().map(Text::as_str);
    let recognized_license = semantic_scholar::recognized_license(label);
    let data = PdfLink {
        // An unrecognized or missing label still says that free to read is not free to reuse.
        license_terms: biomcp_types::license_terms(
            recognized_license.unwrap_or(biodata::License::Other),
        ),
        recognized_license,
        access: link,
    };
    Ok(Section::Data {
        source: Source::SemanticScholar,
        data,
    })
}
/// Semantic Scholar marks a paper with no open copy as closed, in any letter case.
fn closed(link: &biodata::AuthorPaperAccess) -> bool {
    link.status
        .as_ref()
        .is_some_and(|status| status.as_str().eq_ignore_ascii_case("closed"))
}
pub(in crate::article) fn pdf_error(reason: Reason) -> RequestError {
    SourceError {
        source: Source::SemanticScholar,
        reason,
        status: None,
        tls_cause: None,
        retry_after: None,
    }
    .into()
}

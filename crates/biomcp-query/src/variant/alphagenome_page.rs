//! Page every native tensor independently in publisher row-major order.
use biodata::AlphaGenomeDataType;
use biomcp_adapters::alphagenome::{ScoreGroup, ScoreReply, ScoreRequest};
use biomcp_fetch::{BadReply, RequestError};
use biomcp_types::{
    AlphaGenomeScorer, AlphaGenomeScorerPage, PageInfo, Reason, Source, VariantAlphaGenome,
    VariantGet, VariantSection,
};

pub(super) fn page(
    query: &VariantGet,
    request: &ScoreRequest,
    mut reply: ScoreReply,
) -> Result<biomcp_adapters::Mapped<VariantAlphaGenome>, RequestError> {
    let problems = std::mem::take(&mut reply.problems);
    let refusals = reply.refusals;
    mapped(query, request, reply)
        .map(|value| biomcp_adapters::Mapped {
            refusals,
            value,
            problems,
        })
        .map_err(|_| {
            biomcp_fetch::SourceError {
                source: Source::AlphaGenome,
                reason: Reason::BadReply,
                status: None,
                tls_cause: None,
                retry_after: None,
            }
            .into()
        })
}
fn mapped(
    query: &VariantGet,
    request: &ScoreRequest,
    reply: ScoreReply,
) -> Result<VariantAlphaGenome, BadReply> {
    let scorers = reply
        .groups
        .into_iter()
        .enumerate()
        .map(|(ordinal, group)| group_page(query, ordinal, group))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(VariantAlphaGenome {
        build: request.build(),
        variant: reply.variant,
        requested_interval: request.requested_interval()?,
        requested_model_version: String::new(),
        scorers: scorers.into(),
    })
}
fn group_page(
    query: &VariantGet,
    ordinal: usize,
    group: ScoreGroup,
) -> Result<AlphaGenomeScorerPage, BadReply> {
    let shape = group.dimensions()?;
    let total = group.scalars();
    let rows = group.values(
        query.section_offset() as usize,
        query.section_limit() as usize,
    )?;
    let returned = rows.len() as u32;
    // Consume native tensor positions, including refused identities; never repeat or shift axes.
    let next_offset =
        total.min(query.section_offset() as usize + query.section_limit() as usize) as u64;
    Ok(AlphaGenomeScorerPage {
        request_ordinal: ordinal.try_into().map_err(|_| BadReply)?,
        requested_scorer: match ordinal {
            0 => AlphaGenomeScorer::GeneMaskLfcRnaSeq,
            1 => AlphaGenomeScorer::GeneMaskSplicingSpliceSites,
            2 => AlphaGenomeScorer::CenterMaskDiffMeanDnase501,
            _ => return Err(BadReply),
        },
        data_type: AlphaGenomeDataType::Float32,
        shape,
        rows: rows.into(),
        page: PageInfo {
            offset: query.section_offset(),
            returned,
            total: total as u64,
            pool: None,
            truncated: None,
        },
        next: (next_offset < total as u64).then(|| {
            query
                .at_section_offset(next_offset as u32)
                .with_sections(vec![VariantSection::AlphaGenome].into())
        }),
    })
}

use biomcp_types::{ArticleGet, ArticleResolution, ArticleSectionWord, ReplyData, Section, Source};
pub(in crate::article) fn join(
    query: &ArticleGet,
    records: &[super::super::get::Record],
    out: &mut crate::Outcome,
) {
    if !super::selected(query, ArticleSectionWord::Indexing) {
        return;
    }
    let ReplyData::ArticleCards {
        body: Some(cards), ..
    } = &mut out.body
    else {
        return;
    };
    for item in &mut cards.items {
        let Some(ArticleResolution::Resolved { card, .. }) = &item.answer else {
            continue;
        };
        // Europe PMC owns its core cards even when they carry a related PMID.
        if card.identity.europepmc_id().is_some() {
            continue;
        }
        let Some(section) = &mut item.sections else {
            continue;
        };
        if let Some((record, _)) = records
            .iter()
            .find(|(r, _)| r.article.identity.pmid() == card.identity.pmid())
        {
            let data = capped(&record.indexing);
            section.indexing = Some(
                if data.mesh.is_empty()
                    && data.keywords.is_empty()
                    && data.affiliations.total == 0
                    && data.orcids.is_empty()
                {
                    Section::Empty {
                        source: Source::PubMed,
                        record: card
                            .identity
                            .pmid()
                            .and_then(|id| biomcp_types::SourceRecord::asked(Some("PMID"), id)),
                    }
                } else {
                    Section::Data {
                        source: Source::PubMed,
                        data,
                    }
                },
            );
        }
    }
}

/// The indexing section shows the first ten affiliations and their complete count.
fn capped(
    indexing: &biodata::ArticleIndexing,
) -> biodata::ArticleIndexing<biomcp_types::Capped<biodata::Affiliation>> {
    {
        let mut record = biodata::ArticleIndexing::new(biomcp_types::Capped {
            total: indexing.affiliations.len() as u64,
            items: indexing
                .affiliations
                .iter()
                .take(10)
                .cloned()
                .map(biodata::Affiliation::from)
                .collect(),
        });
        record.mesh = indexing.mesh.clone();
        record.keywords = indexing.keywords.clone();
        record.orcids = indexing.orcids.clone();
        record
    }
}

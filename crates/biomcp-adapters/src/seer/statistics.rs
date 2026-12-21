//! Checked native incidence and survival series.
use super::{Page, SPEC, Selection, Statistic, map, raw, read_catalog};
use biodata::{DiseaseStatistic, Text};
use biomcp_fetch::{Endpoint, Freshness, Input, Leg, RequestError};
use biomcp_types::{Reason, Source};

const SERIES: Endpoint = SPEC.get("/render_region_5.php").fresh(Freshness::Days(1));

/// Read one native response and page it locally without another provider request.
pub fn statistics(
    leg: &Leg<'_>,
    query: &Selection,
    limit: u32,
    offset: u32,
) -> Result<Page<DiseaseStatistic>, RequestError> {
    let series = leg.call(
        &SERIES,
        Input::Params(&query.params()),
        biomcp_fetch::Read::<raw::Document>::json_string()
            .check(&|r| {
                let expected = if matches!(query.statistic, Statistic::Survival { .. }) {
                    "rel_rate"
                } else {
                    "rate"
                };
                let site_index = r.info.keys.iter().position(|key| key == "site");
                let matching_site = site_index.is_some_and(|index| {
                    r.data
                        .iter()
                        .all(|(key, _)| key.split('_').nth(index) == Some(query.site.as_str()))
                });
                if r.info.measure == expected && matching_site {
                    Ok(())
                } else {
                    Err(biomcp_decode::BadReply)
                }
            })
            .cache_if(&map::identities_admitted),
    );
    let received = match series {
        Err(RequestError::Source(error)) if error.reason == Reason::BadReply => {
            return Err(catalog_scope(leg, &query.site, error).into());
        }
        result => result?,
    };
    let (catalog, _) = read_catalog(leg)?;
    let (rows, problems) = map::rows(received.value, query, &catalog.formats)
        .map_err(|_| biomcp_fetch::bad_reply(Source::Seer, Some(200)))?;
    Ok(Page {
        window: crate::NativeWindow::local(rows, offset, limit),
        metadata: received.meta,
        problems,
        selectors: Box::default(),
    })
}

// A rejected series alone cannot distinguish an unknown site from a malformed reply.
fn catalog_scope(
    leg: &Leg<'_>,
    site: &Text,
    mut error: biomcp_fetch::SourceError,
) -> biomcp_fetch::SourceError {
    let catalog_leg = leg.sibling(&SPEC);
    let catalog = match read_catalog(&catalog_leg) {
        Ok((catalog, _)) => catalog,
        Err(_) => return error,
    };
    let code = site.as_str().parse::<u32>();
    if !catalog_leg.finish().stale
        && !catalog.sites.is_empty()
        && catalog.sites.iter().all(|entry| {
            entry
                .as_ref()
                .is_some_and(|entry| code.as_ref() != Ok(&entry.value))
        })
    {
        error.reason = Reason::OutOfScope;
    }
    error
}

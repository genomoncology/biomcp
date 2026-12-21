use super::{Format, check, trial};
use biomcp_adapters::{
    cbioportal, ddinter, ema, fda_cdx, fda_dsc, fda_withdrawals, gencc, hgnc, mygene, orphadata,
    pmc_oa, vaers, who_eml, who_ivd, who_pq, wikipathways,
};
use biomcp_fetch::{Find, KeyKind};
use serde_json::json;

const CSV: Format = Format::Csv {
    delimiter: b',',
    preamble_lines: 0,
};

use biomcp_adapters::{clingen, clinvar, fda_signals, gtr};

pub(super) fn ddinter_pairs(
    fetch: &biomcp_fetch::Fetch,
    leg: &biomcp_fetch::Leg<'_>,
    id: &biodata::DrugId,
    partner: Option<&str>,
) -> super::Check<impl std::fmt::Debug + use<>> {
    ddinter::sync(fetch)?;
    Ok(
        ddinter::interactions(leg, id, partner, 50, 0).map(|mapped| {
            let pairs = mapped.value.and_then(|value| {
                let biomcp_types::Section::Data { data, .. } = value.interactions else {
                    return None;
                };
                // Compare the native pair independently of the imported file hash.
                Some(
                    data.records
                        .iter()
                        .map(|row| {
                            (
                                row.anchor().clone(),
                                row.partner().clone(),
                                row.level().cloned(),
                            )
                        })
                        .collect::<Vec<_>>(),
                )
            });
            (pairs, mapped.problems, mapped.refusals)
        })?,
    )
}

inventory_trials![
    source!(
        cbioportal,
        "study/card-section-totals/cbioportal/307b2ec8841d7bba0af32a931d0244073aea45b41c484557cc57444d46641bb7.json",
        Format::Json,
        false,
        |_fetch, leg| cbioportal::studies::profiles(
            leg,
            &"skcm_tcga_pan_can_atlas_2018".parse()?,
            0,
            50
        )
    ),
    source!(
        ddinter,
        "drug/ddinter-synthetic/ddinter/ab8a43a5baef4ab68d915b5d00232703730dff6c3205756437e5027d0e8bdf9a.json",
        CSV,
        true,
        |fetch, leg| { ddinter_pairs(fetch, leg, &"DDInter9001".parse()?, None) }
    ),
    source!(
        ema,
        "drug/ema-text/ema/1854254ba57f4597bd03970bf3664f62fac42eda059bf0022aaf32367297a317.json",
        Format::JsonText,
        true,
        |fetch, leg| {
            ema::sync(fetch)?;
            ema::regulatory(leg, &"EMEA/H/C/000406".parse()?)
        }
    ),
    source!(
        fda_cdx,
        "diagnostic/fda-cdx-application-spellings/fda-cdx/167d3ab4bb08b0aeefdca41747ad9bc93e00c58eb628e35ce82898350f42428b.json",
        Format::Html,
        false,
        |fetch, leg| {
            fda_cdx::sync(fetch)?;
            fda_cdx::search(
                leg,
                &serde_json::from_value(
                    json!({"source":"fda-cdx","drug_application":"NDA219001"}),
                )?,
            )
            .map(|page| (page.items, page.total, page.problems))
        }
    ),
    source!(
        fda_dsc,
        "drug/fda-dsc-index-row-optional/fda-dsc/8925ac0e841b8df31272450464b56636edf75de25eb1d3474a800a2e5bd0c3eb.json",
        Format::Xml,
        true,
        |_fetch, leg| fda_dsc::communications(leg)
    ),
    source!(
        fda_withdrawn_approvals,
        "drug/fda-withdrawn-table-optional/fda-withdrawn-approvals/5e494ccb9e8a9f928c1de46bf8497c5b439d667b2d9d270266236de2c573ed5f.json",
        Format::Xml,
        false,
        |_fetch, leg| fda_withdrawals::read(leg)
    ),
    source!(
        gencc,
        "gene/gencc/gencc/27cb978c0b827c039619c5a849e69876f34c036ecfcd710b6d5249566b7074f8.json",
        CSV,
        false,
        |fetch, leg| {
            gencc::sync(fetch)?;
            gencc::gene(leg, "HGNC:8109".parse()?, &"ODC1".parse()?)
        }
    ),
    source!(
        hgnc,
        "gene/expression/hgnc/0887a33cc809657a2a564d65e8cbfcddf45adc3810a8bfb0653e03b418cf2953.json",
        Format::Csv {
            delimiter: b'\t',
            preamble_lines: 0
        },
        false,
        |fetch, leg| {
            hgnc::sync(fetch, hgnc::HgncBundle::Complete)?;
            hgnc::lookup(leg, Find::Exact(KeyKind::Symbol, "CLDN18"))
        }
    ),
    source!(
        mygene,
        "gene/main/mygene/8aa9d0c50b2160fe408060117585443273e942c86e6c77d0f58a1865b8441692.json",
        Format::Json,
        false,
        |_fetch, leg| {
            let result = mygene::genes(leg, &["673".parse()?]);
            let batch = result.into_iter().next().ok_or("MyGene batch missing")?;
            batch
                .result
                .map(|rows| (rows, batch.problems, batch.refusals))
        }
    ),
    source!(
        orphadata,
        "disease/orphanet-only/orphadata/c838308fd63b321859536b19354d76c887fbfcb204a56e70ea5b1754c7b27318.json",
        Format::Xml,
        false,
        |fetch, leg| {
            let biomcp_adapters::decl::BundleReply::Standard(import, _) =
                biomcp_adapters::decl::Bundle::ORPHADATA_XREFS.sync(fetch)
            else {
                return Err("Orphadata did not return a standard bundle".into());
            };
            import?;
            orphadata::card(leg, &"Orphanet:90051".parse()?)
        }
    ),
    source!(
        pmc_oa,
        "article/fulltext/part-range/pmc-oa/7342c2b2ddde6d870fa868b90050eeb1631945a022136a9b776526782993fbe3.json",
        Format::JsonText,
        true,
        |_fetch, leg| pmc_oa::read(leg, "PMC5606870".parse()?, Some("28944238".parse()?))
    ),
    source!(
        vaers,
        "adverse-event/vaers-symptoms-by-reports/vaers/a6aa0bfce374ffeb0157a8a1a1ac193d48e9ee7dfdb2b9a9669fd99525c3b161.json",
        Format::Xml,
        false,
        |_fetch, leg| vaers::read(leg, "COVID19", biomcp_types::VaersSection::Symptoms)
    ),
    source!(
        who_eml,
        "drug/who-eml/who-eml/8d319e3bfc415a205ee180adf7fe44252a75bc62d61f99e171840725140b6687.json",
        Format::Json,
        true,
        |_fetch, leg| who_eml::essential_medicines(leg, "479", 50, 0)
    ),
    source!(
        who_ivd,
        "diagnostic/who-synthetic/who-ivd/92e67f7834294bfa2c760074d13c8ee083e03b4e1a1571ad0aad3b36469b4109.json",
        CSV,
        false,
        |fetch, leg| {
            who_ivd::sync(fetch)?;
            who_ivd::get(
                leg,
                &serde_json::from_value(json!({"id":"0999-999-99","source":"who-ivd"}))?,
            )
            .map(|(row, _)| row)
        }
    ),
    source!(
        who_pq,
        "drug/who-synthetic/who-pq/cb08866b648e3cc07f70f0482c18ba375ca781dfae95d246f8cd7bbcd6dde597.json",
        CSV,
        false,
        |fetch, leg| {
            who_pq::sync(fetch)?;
            who_pq::get(leg, &"SYN-0002".parse()?).map(|(row, _)| row)
        }
    ),
    source!(
        wikipathways,
        "pathway/empty-relations/wikipathways/ae553a9a4dd37ba1fdb21befe11eb558d15e97ac56f4117d0f5abd4d3471e668.json",
        Format::Xml,
        false,
        |_fetch, leg| wikipathways::members(leg, &"WP5098".parse()?)
    ),
    source!(
        clingen,
        "gene/clingen/clingen/28dc43879841858d45a9b24bc647b549f240403b88ad3ecb0057bb667a5cf96d.json",
        Format::Csv {
            delimiter: b',',
            preamble_lines: 4
        },
        false,
        |_fetch, leg| clingen::validity(leg, "HGNC:7127".parse()?, &"MLH1".parse()?)
    ),
    source!(
        clinvar,
        "variant/search/clinvar-gene/clinvar/7b4c8e02afe6f55a9855b6fd2adc193e7c214a6100947868ba65e7d8e8c0887b.json",
        Format::Json,
        true,
        |_fetch, leg| clinvar::search(
            leg,
            &serde_json::from_value(json!({"gene":"DMD","source":"clinvar","limit":10}))?
        )
    ),
    source!(
        fda_safety_signals,
        "drug/fda-signal-archive-link-optional/fda-safety-signals/fd8d024bece19a823275ce78a2601ad97759c9c00f0bbcdb8cd95ac8890d9a59.json",
        Format::Xml,
        true,
        |_fetch, leg| fda_signals::read(leg, None)
    ),
    source!(
        gtr,
        "diagnostic/gtr-words/gtr/6d1ff42106ca0f1c94c1101ccb2c0e404f04d74b902cab5bde1c09e38060bcdc.json",
        Format::Csv {
            delimiter: b'\t',
            preamble_lines: 0
        },
        true,
        |fetch, leg| {
            gtr::sync(fetch)?;
            gtr::search(
                leg,
                &serde_json::from_value(json!({"source":"gtr","gene":"PTEN"}))?,
            )
            .map(|out| (out.items, out.total, out.problems, out.refusals))
        }
    ),
];

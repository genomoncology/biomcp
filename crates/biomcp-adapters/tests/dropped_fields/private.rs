//! Licensed and noncommercial reply rows may only be replayed from outside Git.
//! Set BIOMCP_PRIVATE_REPLIES to a directory of native captures grouped by source.
use super::{Check, Format, Replay, bundles, inventory, trial, verify};
use biomcp_adapters::{oncokb, semantic_scholar, who_ivd, who_pq};
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

#[expect(
    clippy::disallowed_methods,
    reason = "Read the private fixture directory and report when private replays are skipped"
)]
pub(super) fn trials() -> Vec<Trial> {
    let Some(root) = std::env::var_os("BIOMCP_PRIVATE_REPLIES").map(PathBuf::from) else {
        let _ = writeln!(
            std::io::stderr(),
            "Private publisher replays skipped because BIOMCP_PRIVATE_REPLIES is unset: \
             OncoKB, DDInter, WHO IVD, WHO PQ, Semantic Scholar recommendations"
        );
        return vec![];
    };
    let ddinter_root = root.clone();
    let ivd_root = root.clone();
    let pq_root = root.clone();
    let oncokb_root = root.clone();
    vec![
        trial("private/oncokb", move || {
            let mut replay = Replay::open_at(
                &oncokb_root,
                "oncokb/9d8b227cb867f6f08cd10c25fa4ed6d734504dadc351cbb8ca814c80ac758f5f.json",
                false,
            )?;
            let body = replay.body()?;
            let actual = inventory(
                "oncokb",
                &mut replay,
                &body,
                Format::JsonTextRows(""),
                |_, leg| Ok(oncokb::gene(leg, &"TP53".parse()?, "7157".parse()?)?),
            )?;
            verify("oncokb", include_str!("oncokb.txt"), &actual)
        }),
        trial("private/ddinter", move || ddinter(&ddinter_root)),
        trial("private/who-ivd", move || who_ivd(&ivd_root)),
        trial("private/who-pq", move || who_pq(&pq_root)),
        trial("private/semantic-scholar-recommendations", move || {
            let mut replay = Replay::open_at(
                &root, "semantic-scholar/3635cb8d5df7d0b6cdb3c77b389de00056cb1916b2710c938b5c3b58cd8deace.json", false,
            )?.with_spec(&semantic_scholar::RECOMMEND_SPEC)?;
            let body = replay.body()?;
            let actual = inventory(
                "semantic scholar",
                &mut replay,
                &body,
                Format::JsonTextRows("/recommendedPapers"),
                |_, leg| {
                    Ok(semantic_scholar::recommendations(
                        leg,
                        &["34096690".parse()?],
                        &[],
                        5,
                    )?)
                },
            )?;
            verify(
                "semantic scholar",
                include_str!("semantic_scholar_recommendations.txt"),
                &actual,
            )
        }),
    ]
}

const CSV: Format = Format::Csv {
    delimiter: b',',
    preamble_lines: 0,
};

fn first_row(body: &Value) -> Check<csv::StringRecord> {
    let text = body.as_str().ok_or("recorded table is not text")?;
    let row = csv::Reader::from_reader(text.as_bytes())
        .records()
        .next()
        .ok_or("recorded table has no rows")??;
    Ok(row)
}

fn ddinter(root: &Path) -> Check {
    let mut replay = Replay::open_at(
        root,
        "ddinter/ab8a43a5baef4ab68d915b5d00232703730dff6c3205756437e5027d0e8bdf9a.json",
        true,
    )?;
    let body = replay.body()?;
    let row = first_row(&body)?;
    let id = row.get(0).ok_or("DDInter anchor missing")?.parse()?;
    let partner = row.get(2).ok_or("DDInter partner missing")?;
    let actual = inventory("ddinter", &mut replay, &body, CSV, |fetch, leg| {
        bundles::ddinter_pairs(fetch, leg, &id, Some(partner))
    })?;
    verify("ddinter", include_str!("ddinter.txt"), &actual)
}

fn who_ivd(root: &Path) -> Check {
    let mut replay = Replay::open_at(
        root,
        "who-ivd/92e67f7834294bfa2c760074d13c8ee083e03b4e1a1571ad0aad3b36469b4109.json",
        false,
    )?;
    let body = replay.body()?;
    let row = first_row(&body)?;
    let id = row.get(2).ok_or("WHO IVD product ID missing")?;
    let query = serde_json::from_value(json!({"id":id,"source":"who-ivd"}))?;
    let actual = inventory("WHO IVD", &mut replay, &body, CSV, |fetch, leg| {
        who_ivd::sync(fetch)?;
        Ok(who_ivd::get(leg, &query)?.0)
    })?;
    verify("WHO IVD", include_str!("who_ivd.txt"), &actual)
}

fn who_pq(root: &Path) -> Check {
    let mut replay = Replay::open_at(
        root,
        "who-pq/cb08866b648e3cc07f70f0482c18ba375ca781dfae95d246f8cd7bbcd6dde597.json",
        false,
    )?;
    let body = replay.body()?;
    let row = first_row(&body)?;
    let id = row.get(0).ok_or("WHO PQ product ID missing")?.parse()?;
    let actual = inventory("WHO PQ", &mut replay, &body, CSV, |fetch, leg| {
        who_pq::sync(fetch)?;
        Ok(who_pq::get(leg, &id)?.0)
    })?;
    verify("WHO PQ", include_str!("who_pq.txt"), &actual)
}

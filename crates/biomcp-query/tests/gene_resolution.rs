//! Cache mutation and a short per-call deadline unavailable through the binary.
#![expect(
    clippy::unwrap_used,
    reason = "Fixture setup must fail on invalid checked inputs"
)]
use biomcp_fetch::{Fetch, FetchConfig, Mode, PacingOverride, PacingRate, SourcePacing};
use biomcp_test_support::recordings as recording_support;
use biomcp_test_support::wait::machine_wait;
use std::{path::PathBuf, time::Duration};
fn replay(dir: PathBuf) -> Fetch {
    replay_paced(dir, SourcePacing::default())
}
fn replay_paced(dir: PathBuf, source_pacing: SourcePacing) -> Fetch {
    Fetch::open(FetchConfig {
        mode: Mode::Replay { dir },
        source_pacing,
        ..Default::default()
    })
    .unwrap()
}
/// ClinGen paced at one request per `seconds`. Local SQLite work is bounded in wall time by what
/// remains of a replay budget, so budget tests scale replay time up to leave seconds, not
/// milliseconds, for it under gate load (1250).
fn clingen_paced(seconds: u16) -> SourcePacing {
    let mut pacing = SourcePacing::default();
    pacing
        .insert(
            biomcp_adapters::clingen::SPEC.quota,
            PacingOverride {
                rate: Some(PacingRate {
                    requests: 1,
                    seconds,
                }),
                ..PacingOverride::default()
            },
        )
        .unwrap();
    pacing
}
/// The default context with a 20-second command budget.
fn context(fetch: &Fetch) -> biomcp_query::Ctx<'_> {
    biomcp_query::Ctx {
        ncbi_email: None,
        fetch,
        budget: machine_wait(Duration::from_secs(20)),
        fresh: false,
        drug_name_limit: biomcp_query::DRUG_NAME_LIMIT,
        drug_name_lookup: biomcp_query::DRUG_NAME_LOOKUP,
        label_bytes: biomcp_query::LABEL_BYTES,
        trial_batch_bytes: biomcp_query::TRIAL_BATCH_BYTES,
        fit_deadline: biomcp_query::FIT_DEADLINE,
    }
}
#[test]
// Expire only the case-owned documented cache metadata.
fn stale_identity_and_annotation_sources_make_only_their_answers_partial() {
    use biomcp_fetch::ReplayCache;
    use biomcp_query::run;
    use biomcp_types::{GeneGet, GeneSearch, ReplyData, Request, Source, SourceState, Status};
    let directory = tempfile::tempdir().unwrap();
    let case_path = directory.path().join("case");
    let cache = ReplayCache::create_case_with_owners(&case_path, &[]).unwrap();
    let recordings = directory.path().join("recordings");
    let original = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/replies/gene/main");
    recording_support::copy_capture(&original, &recordings, |_, record| {
        recording_support::cache_acquisition(record, 42);
    })
    .unwrap();
    let query = Request::GetGene(GeneGet::new(vec!["BRAF".parse().unwrap()].into()).unwrap());
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay { dir: recordings },
        replay_cache: Some(cache.clone()),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(run(&context(&fetch), &query).status(), Status::Complete);
    drop(fetch);
    let database = rusqlite::Connection::open(case_path.join("replay.sqlite")).unwrap();
    database
        .execute("UPDATE bundle SET fresh_until=0", [])
        .unwrap();
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Offline,
        replay_cache: Some(cache),
        ..Default::default()
    })
    .unwrap();
    let cx = context(&fetch);
    let outcome = run(&cx, &query);
    assert_eq!(outcome.status(), Status::Partial);
    assert_eq!(outcome.sources[0].source, Source::Hgnc);
    assert_eq!(outcome.sources[0].state, SourceState::Stale);
    assert_eq!(outcome.sources[1].state, SourceState::Ok);
    let ReplyData::GeneCards {
        body: Some(cards), ..
    } = outcome.body
    else {
        panic!("gene cards");
    };
    assert_eq!(cards.items[0].status, Status::Partial);
    let search =
        Request::SearchGene(GeneSearch::new(None, Some("9p21.3".parse().unwrap()), 10, 0).unwrap());
    assert_eq!(run(&cx, &search).status(), Status::Partial);
    database
        .execute("UPDATE bundle SET fresh_until=9223372036854775807", [])
        .unwrap();
    database
        .execute("UPDATE reply SET fresh_until=0", [])
        .unwrap();
    let outcome = run(&cx, &query);
    assert_eq!(outcome.status(), Status::Partial);
    assert_eq!(outcome.sources[0].state, SourceState::Ok);
    assert_eq!(outcome.sources[1].source, Source::MyGene);
    assert_eq!(outcome.sources[1].state, SourceState::Stale);
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "Mutate isolated public recordings"
)]
fn clingen_local_failure_survives_later_source_deadline() {
    use biomcp_fetch::RequestError;
    use biomcp_query::{Ctx, run};
    use biomcp_types::{GeneGet, GeneSectionWord, Request};
    let directory = tempfile::tempdir().unwrap();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/replies/gene/clingen");
    for source in ["hgnc", "clingen"] {
        std::fs::create_dir(directory.path().join(source)).unwrap();
        for entry in std::fs::read_dir(root.join(source)).unwrap() {
            let path = entry.unwrap().path();
            let mut record: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            if record["url"].as_str().unwrap().contains("dosage") {
                continue;
            }
            record["exchanges"][0]["delay_ms"] = 0.into();
            // Remove annotation IDs so this isolates the ClinGen local/source boundary.
            if source == "hgnc" {
                let body = record["exchanges"][0]["body"]["value"].as_str().unwrap();
                let mut lines = body.lines();
                let header = lines.next().unwrap();
                if let Some(index) = header.split('\t').position(|v| v == "entrez_id") {
                    let mut output = format!("{header}\n");
                    for line in lines {
                        let mut cells: Vec<_> = line.split('\t').collect();
                        cells[index] = "";
                        output.push_str(&cells.join("\t"));
                        output.push('\n');
                    }
                    record["exchanges"][0]["body"]["value"] = output.into();
                }
            }
            std::fs::write(
                directory
                    .path()
                    .join(source)
                    .join(path.file_name().unwrap()),
                serde_json::to_vec(&record).unwrap(),
            )
            .unwrap();
        }
    }
    // ClinGen paced at one request per 3 s: validity at 0 s, TP53 dosage (unrecorded) at 3 s,
    // and MLH1 dosage at 6 s, past the 5.5 s budget and under ClinGen's 8 s request limit.
    // Local SQLite work is bounded in wall time by what remains of the budget, so 5.5 s remain
    // for storing the HGNC and validity bundles and 2.5 s after the TP53 dosage read (1250).
    let fetch = replay_paced(directory.path().to_owned(), clingen_paced(3));
    let query = Request::GetGene(
        GeneGet::with_sections(
            vec!["TP53".parse().unwrap(), "MLH1".parse().unwrap()].into(),
            vec![GeneSectionWord::ClinGen].into(),
        )
        .unwrap(),
    );
    let outcome = run(
        &Ctx {
            ncbi_email: None,
            fetch: &fetch,
            budget: Duration::from_millis(5500),
            fresh: false,
            drug_name_limit: biomcp_query::DRUG_NAME_LIMIT,
            drug_name_lookup: biomcp_query::DRUG_NAME_LOOKUP,
            label_bytes: biomcp_query::LABEL_BYTES,
            trial_batch_bytes: biomcp_query::TRIAL_BATCH_BYTES,
            fit_deadline: biomcp_query::FIT_DEADLINE,
        },
        &query,
    );
    assert_eq!(
        outcome
            .sources
            .iter()
            .find(|source| source.source == biomcp_types::Source::ClinGen)
            .unwrap()
            .reason,
        Some(biomcp_types::Reason::DeadlineExceeded)
    );
    assert!(
        matches!(outcome.local, Some(RequestError::Recording(_))),
        "a later source failure must retain the earlier local error: {:?}",
        outcome.local
    );
}

#[test]
fn concurrent_replay_annotations_and_bundle_publication_keep_checked_sections() {
    use biomcp_query::run;
    use biomcp_types::{GeneGet, GeneSectionWord, Request, Status};
    let query = Request::GetGene(
        GeneGet::with_sections(
            ["MLH1", "MSH2", "MSH6", "PMS2", "EPCAM"]
                .into_iter()
                .map(|id| id.parse().unwrap())
                .collect(),
            vec![GeneSectionWord::ClinGen].into(),
        )
        .unwrap(),
    );
    // Feature: cache-resilience. The public query fans out annotation admission
    // and bundle publication on the same Fetch; each iteration owns its cache.
    for attempt in 0..16 {
        let fetch = replay(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/replies/gene/clingen"),
        );
        let outcome = run(&context(&fetch), &query);
        assert_eq!(
            outcome.status(),
            Status::Complete,
            "concurrent replay attempt {attempt}: local={:?}; sources={:?}",
            outcome.local,
            outcome.sources
        );
        assert!(
            outcome.local.is_none(),
            "concurrent replay attempt {attempt} had local error: {:?}",
            outcome.local
        );
    }
}

fn pos(chr: &str, start: u32, end: u32) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    map.insert("chr".into(), serde_json::Value::String(chr.into()));
    map.insert("start".into(), serde_json::Value::from(start));
    map.insert("end".into(), serde_json::Value::from(end));
    map.insert("strand".into(), serde_json::Value::from(1));
    serde_json::Value::Object(map)
}

fn rewrite_hgnc_location(body: &str, symbol: &str, location: &str) -> String {
    let mut lines = body.lines();
    let header = lines.next().unwrap();
    let sym_i = header.split('\t').position(|v| v == "symbol").unwrap();
    let loc_i = header.split('\t').position(|v| v == "location").unwrap();
    let mut output = format!("{header}\n");
    for line in lines {
        let mut cells: Vec<_> = line.split('\t').collect();
        if cells.get(sym_i) == Some(&symbol)
            && let Some(cell) = cells.get_mut(loc_i)
        {
            *cell = location;
        }
        output.push_str(&cells.join("\t"));
        output.push('\n');
    }
    output
}

fn mutate_mygene_spans(
    record: &mut serde_json::Value,
    grch38: Option<&serde_json::Value>,
    grch37: &serde_json::Value,
) {
    if let Some(row) = record.pointer_mut("/exchanges/0/body/value/0")
        && let Some(object) = row.as_object_mut()
    {
        match grch38 {
            Some(value) => {
                object.insert("genomic_pos".into(), value.clone());
            }
            None => {
                object.remove("genomic_pos");
            }
        }
        object.insert("genomic_pos_hg19".into(), grch37.clone());
    }
}

fn run_mutated_span_gene(
    symbol: &str,
    location: &str,
    grch38: Option<serde_json::Value>,
    grch37: serde_json::Value,
) -> (Vec<(String, String)>, Vec<String>) {
    use biomcp_query::run;
    use biomcp_types::{GeneGet, GeneResolution, ReplyData, Request, Source, SourceNotice, Status};
    let directory = tempfile::tempdir().unwrap();
    let recordings = directory.path().join("recordings");
    let original =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/replies/gene/span-chromosomes");
    recording_support::copy_capture(&original, &recordings, |source, record| {
        if source == "hgnc"
            && record
                .get("url")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|url| url.contains("hgnc_complete_set"))
            && let Some(value) = record.pointer_mut("/exchanges/0/body/value")
            && let Some(body) = value.as_str()
        {
            *value = rewrite_hgnc_location(body, symbol, location).into();
        }
        if source == "mygene" {
            mutate_mygene_spans(record, grch38.as_ref(), &grch37);
        }
    })
    .unwrap();
    let fetch = replay(recordings);
    let query = Request::GetGene(GeneGet::new(vec![symbol.parse().unwrap()].into()).unwrap());
    let outcome = run(&context(&fetch), &query);
    assert_eq!(
        outcome.status(),
        Status::Complete,
        "{symbol} card should stay complete"
    );
    let notices = outcome
        .sources
        .iter()
        .find(|s| s.source == Source::MyGene)
        .unwrap()
        .notices
        .iter()
        .filter_map(|notice| match notice {
            SourceNotice::RequestGuidance { message, .. } => Some(message.to_string()),
            _ => None,
        })
        .collect();
    let cards = match &outcome.body {
        ReplyData::GeneCards { body, .. } => body.as_ref(),
        _ => None,
    }
    .unwrap();
    let gene = match cards.items.first().and_then(|item| item.answer.as_ref()) {
        Some(GeneResolution::Resolved { gene, .. }) => Some(gene),
        _ => None,
    }
    .unwrap();
    let spans = gene
        .spans
        .iter()
        .map(|s| {
            (
                s.build.map_or_else(String::new, |b| b.to_string()),
                s.chromosome.name(),
            )
        })
        .collect();
    (spans, notices)
}

#[test]
fn gene_span_par_keeps_x_and_y_and_drops_stray() {
    use serde_json::Value;
    let (spans, notices) = run_mutated_span_gene(
        "SHOX",
        "Xp22.33 and Yp11.32",
        Some(Value::Array(vec![
            pos("X", 624_344, 659_411),
            pos("Y", 624_344, 659_411),
        ])),
        Value::Array(vec![pos("X", 585_079, 620_146), pos("Y", 585_079, 620_146)]),
    );
    assert_eq!(
        spans,
        vec![
            ("GRCh38".into(), "X".into()),
            ("GRCh38".into(), "Y".into()),
            ("GRCh37".into(), "X".into()),
            ("GRCh37".into(), "Y".into()),
        ],
        "SHOX must keep both X and Y GRCh37 spans"
    );
    assert!(
        notices.is_empty(),
        "SHOX with one span per chromosome on X and Y needs no notice: {notices:?}"
    );
    let (spans, notices) = run_mutated_span_gene(
        "SHOX",
        "Xp22.33 and Yp11.32",
        Some(Value::Array(vec![
            pos("X", 624_344, 659_411),
            pos("Y", 624_344, 659_411),
        ])),
        Value::Array(vec![
            pos("X", 585_079, 620_146),
            pos("Y", 585_079, 620_146),
            pos("14", 100, 200),
        ]),
    );
    assert_eq!(spans.len(), 4, "stray chromosome 14 must be dropped");
    assert_eq!(
        notices,
        vec![
            "MyGene listed a GRCh37 span for SHOX on chromosome 14 that conflicts with \
             chromosomes X, Y and was omitted."
        ],
        "SHOX conflict notice should name both X and Y"
    );
}

#[test]
fn gene_span_hgnc_only_grch38_only_and_unlocalized() {
    use serde_json::Value;
    let (spans, notices) = run_mutated_span_gene(
        "BRAF",
        "17q12",
        None,
        Value::Array(vec![pos("17", 34_522_268, 34_524_157), pos("1", 100, 200)]),
    );
    assert_eq!(
        spans,
        vec![("GRCh37".into(), "17".into())],
        "HGNC location alone should keep chromosome 17 and drop chromosome 1"
    );
    assert_eq!(notices.len(), 1, "HGNC-only mismatch must emit one notice");
    let (spans, notices) = run_mutated_span_gene(
        "BRAF",
        "",
        Some(pos("11", 112_959_275, 112_963_488)),
        Value::Array(vec![
            pos("11", 112_830_002, 112_834_182),
            pos("2", 100, 200),
        ]),
    );
    assert_eq!(
        spans,
        vec![
            ("GRCh38".into(), "11".into()),
            ("GRCh37".into(), "11".into()),
        ],
        "GRCh38 alone should keep chromosome 11 and drop chromosome 2 when HGNC location is empty"
    );
    assert_eq!(
        notices.len(),
        1,
        "GRCh38-only mismatch must emit one notice"
    );
    let (spans, notices) = run_mutated_span_gene(
        "BRAF",
        "unplaced",
        None,
        Value::Array(vec![pos("5", 100, 200)]),
    );
    assert!(
        spans.is_empty(),
        "uncorroborated GRCh37 span without HGNC or GRCh38 chromosome must be dropped"
    );
    assert_eq!(
        notices,
        vec![
            "MyGene listed a GRCh37 span for BRAF on chromosome 5 without a matching HGNC \
             location or GRCh38 chromosome and it was omitted."
        ],
        "uncorroborated GRCh37 omission should be noted once"
    );
}

#[test]
fn gene_span_unparsed_and_mitochondrial_hgnc_locations_validate_grch37() {
    use serde_json::Value;
    for (location, expected_chr, wrong_chr) in [
        ("mitochondria", "MT", "1"),
        ("Xp21.2-p21.1", "X", "1"),
        ("14", "14", "2"),
        ("14 unplaced", "14", "2"),
        ("11p15.5 not on reference assembly", "11", "2"),
        ("13cen GRCh38 patch", "13", "2"),
        ("17q23-qter", "17", "2"),
        ("22pter-q11", "22", "2"),
        ("10q23.3 or 10q24.2", "10", "2"),
        ("X", "X", "2"),
    ] {
        let (spans, notices) = run_mutated_span_gene(
            "BRAF",
            location,
            None,
            Value::Array(vec![pos(expected_chr, 100, 200), pos(wrong_chr, 300, 400)]),
        );
        assert_eq!(
            spans,
            vec![("GRCh37".into(), expected_chr.into())],
            "HGNC location {location:?} should keep {expected_chr} and drop {wrong_chr}"
        );
        assert_eq!(
            notices.len(),
            1,
            "HGNC location {location:?} should emit one conflict notice"
        );
    }

    // Combined drop + multiple remaining spans on the right chromosome emits both notices once.
    let (spans, notices) = run_mutated_span_gene(
        "H3C2",
        "6p22.2",
        Some(pos("6", 26_028_850, 26_032_102)),
        Value::Array(vec![
            pos("6", 26_020_718, 26_021_186),
            pos("6", 26_031_817, 26_032_288),
            pos("17", 1_000, 2_000),
        ]),
    );
    assert_eq!(spans.len(), 3, "both matching chr6 spans should stay");
    assert_eq!(
        notices,
        vec![
            "MyGene listed a GRCh37 span for H3C2 on chromosome 17 that conflicts with \
             chromosome 6 and was omitted.",
            "MyGene lists 2 GRCh37 spans for H3C2 on chromosome 6 with no source field \
             distinguishing one; all are kept.",
        ],
        "combined drop and multiplicity should emit both notices once"
    );
}

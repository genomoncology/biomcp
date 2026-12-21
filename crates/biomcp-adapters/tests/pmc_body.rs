//! Parser security boundary: verify complete text survives fragmenting, outside the adapter API.
use biomcp_adapters::pmc_oa;
use biomcp_fetch::{Fetch, FetchConfig, Mode};
use biomcp_test_support::wait::machine_wait;
use std::{path::Path, time::Duration};
#[test]
fn bounded_parts_preserve_original_unicode_rows_and_escapes()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/replies/article/fulltext/synthetic");
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay { dir },
        ..FetchConfig::default()
    })?;
    let leg = fetch.leg(
        &pmc_oa::SPEC,
        fetch.deadline(machine_wait(Duration::from_secs(20))),
    );
    let document = pmc_oa::read(&leg, "PMC5606870".parse()?, None)?
        .value
        .ok_or("missing body")?;
    let mut reconstructed = vec![String::new(); document.body.rows.len()];
    for part in &document.body.parts {
        assert!(part.meta.tokens <= 4000);
        for row in &part.rows {
            reconstructed
                .get_mut(row.source_row)
                .ok_or("bad source row")?
                .push_str(document.body.fragment(row));
        }
    }
    assert_eq!(
        reconstructed,
        document
            .body
            .rows
            .iter()
            .map(|r| r.markdown.as_str().to_owned())
            .collect::<Vec<_>>()
    );
    assert!(
        document
            .body
            .rows
            .iter()
            .any(|r| r.plain.as_str() == format!("Large {}", "αβ\\\" ".repeat(5000)))
    );
    assert!(reconstructed.contains(&"| AXIN2 row | Value |".to_owned()));
    assert!(reconstructed.contains(&format!("| Large cell | {} |", "β".repeat(13000))));
    assert!(reconstructed.contains(&"Trailing body text.".to_owned()));
    assert_eq!(document.version.processing_version, Some(12));
    assert!(
        document
            .body
            .rows
            .iter()
            .any(|r| r.references.iter().any(|id| id.as_str() == "B1"))
    );
    assert!(
        document
            .body
            .references
            .iter()
            .any(|r| r.id.as_str() == "B1"
                && r.pmid.is_some_and(|id| id.get() == 1)
                && r.doi.is_some())
    );
    Ok(())
}

#[test]
fn floats_group_parts_follow_body_and_scope_matches_read_elements()
-> Result<(), Box<dyn std::error::Error>> {
    use biomcp_adapters::jats::Body;
    use biomcp_fetch::xml::XmlReply;

    let floats_xml = concat!(
        "<article><front><article-meta><article-id pub-id-type=\"pmc\">12345</article-id>",
        "</article-meta></front><body><sec><title>Intro</title><p>Body text.</p></sec></body>",
        "<floats-group>",
        "<fig id=\"F1\"><label>Figure 1</label><caption><title>Flow</title><p>Caption text.</p></caption><graphic/></fig>",
        "<fig id=\"F2\"><graphic/></fig>",
        "<table-wrap-group><table-wrap id=\"T1\"><label>Table 1</label><caption><title>First</title></caption>",
        "<table><thead><tr><th>Col</th></tr></thead><tbody><tr><td>Optional</td></tr></tbody></table>",
        "</table-wrap></table-wrap-group>",
        "</floats-group></article>"
    );
    let body = Body::decode_xml(floats_xml).map_err(|_| "decode floats-group")?;
    let titles: Vec<_> = body
        .parts
        .iter()
        .map(|part| part.meta.part.title.as_ref().map(|title| title.as_str()))
        .collect();
    assert_eq!(
        titles,
        vec![Some("Intro"), Some("Figure 1"), Some("Table 1")]
    );
    assert_eq!(
        body.scope("PMC"),
        "PMC body sections, tables and figure captions"
    );

    let sections_only =
        "<article><body><sec><title>Only</title><p>No tables.</p></sec></body></article>";
    let sections_body = Body::decode_xml(sections_only).map_err(|_| "decode sections-only")?;
    assert_eq!(sections_body.scope("PMC"), "PMC body sections");

    let image_only_table = concat!(
        "<article><body><sec><title>Results</title><p>Text.</p></sec></body>",
        "<floats-group><table-wrap id=\"T1\"><label>Table 1</label><caption><title>Scan</title></caption>",
        "<graphic/></table-wrap></floats-group></article>"
    );
    let image_body = Body::decode_xml(image_only_table).map_err(|_| "decode image-only table")?;
    assert_eq!(
        image_body.scope("PMC"),
        "PMC body sections and table captions (table rows unavailable)"
    );

    let back_table = concat!(
        "<article><body><sec><title>Results</title><p>Text.</p></sec></body>",
        "<back><app-group><app><table-wrap id=\"A1\"><label>Table A1</label>",
        "<table><tbody><tr><td>Appendix</td></tr></tbody></table></table-wrap></app></app-group></back></article>"
    );
    let back_body = Body::decode_xml(back_table).map_err(|_| "decode back table")?;
    assert_eq!(
        back_body.scope("PMC"),
        "PMC body sections (back-matter tables not read)"
    );
    Ok(())
}

//! FDA Drug Safety Communications: a program that is not BioMCP gets no communication from saved
//! copies BioMCP's live read refuses. The copies are synthetic, each beside one that converts.

use biomcp_adapters::fda_dsc;

const ID: &str = "00000000-0000-4000-8000-000000000001";
const PAGE: &[u8] =
    br#"<div class="col-md-8" role="main"><p>[09-01-2021] FDA Drug Safety Communication</p></div>"#;

/// FDA's index table with one row, linking the communication at `path`.
fn index(path: &str) -> Vec<u8> {
    format!(
        r#"<table summary="Drug Safety Communications"><tr><th>Date</th><th>Title</th></tr>
<tr><td>09-01-2021</td><td><a href="{path}" data-entity-uuid="{ID}">A communication</a></td></tr></table>"#
    )
    .into_bytes()
}

#[test]
fn an_index_link_outside_fda_drug_pages_is_refused() {
    let listed = fda_dsc::to_communication(
        &index("/drugs/drug-safety-and-availability/a-communication"),
        ID,
        PAGE,
    );
    assert!(
        matches!(listed, Ok(Some(_))),
        "a link under /drugs/ converts: {listed:?}"
    );
    for path in [
        "/about-fda/a-communication",
        "/drugs/../about-fda/a-communication",
        "/drugs/a%2Fcommunication",
        "/drugs/a\\communication",
        "/drugs/a\u{7}communication",
    ] {
        let refused = fda_dsc::to_communication(&index(path), ID, PAGE);
        assert!(
            refused.is_err(),
            "{path} is refused, as BioMCP's get refuses it: {refused:?}"
        );
    }
}

#[test]
fn a_page_without_visible_text_is_refused() {
    let index = index("/drugs/drug-safety-and-availability/a-communication");
    let blank =
        br#"<div class="col-md-8" role="main"><p> </p><script>var page = 1;</script></div>"#;
    let read = fda_dsc::to_communication(&index, ID, PAGE);
    assert!(
        matches!(read, Ok(Some(_))),
        "a page with text converts: {read:?}"
    );
    let refused = fda_dsc::to_communication(&index, ID, blank);
    assert!(
        refused.is_err(),
        "a page with no visible text is refused, as BioMCP's get refuses it: {refused:?}"
    );
}

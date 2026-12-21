//! PubMed ESearch notices carry only warnings that name something. Recorded command replies
//! with rows hold no warning list, so the empty lists NCBI sends are checked here.
use super::{raw, search_result};
use biomcp_types::SourceNotice;

#[test]
fn empty_warning_lists_make_no_notice() {
    let reply: raw::Search = serde_json::from_str(
        r#"{"esearchresult":{"count":"0","retmax":"0","retstart":"0","idlist":[],
        "errorlist":{"phrasesnotfound":[],"fieldsnotfound":[]},
        "warninglist":{"phrasesignored":[],"quotedphrasesnotfound":["\"x y\""],
        "outputmessages":["No items found."]}}}"#,
    )
    .expect("reply");
    let names: Vec<_> = search_result(reply.esearchresult)
        .notices
        .into_iter()
        .map(|notice| match notice {
            SourceNotice::PubmedWarning { name, phrases } => (name, phrases.len()),
            other => panic!("unexpected notice {other:?}"),
        })
        .collect();
    assert_eq!(
        names,
        [
            ("outputmessages".to_owned(), 1),
            ("quotedphrasesnotfound".to_owned(), 1)
        ]
    );
}

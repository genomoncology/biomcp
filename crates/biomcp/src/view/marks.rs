//! Turn the article reader's Markdown back into the words the source wrote.
use biomcp_types::{ArticleCards, ArticleEvidenceResult, ArticleTextResult, ResponseBody};

/// Replies whose Markdown fields all come from the article reader. It puts a backslash before
/// every star, underscore, bracket and backtick in the source, so a bare star is its own mark.
/// Trial text is Markdown as its source wrote it, where a star can be a bullet.
pub(super) fn written_by_reader(identity: &str) -> bool {
    [
        ArticleCards::SCHEMA,
        ArticleTextResult::SCHEMA,
        ArticleEvidenceResult::SCHEMA,
    ]
    .contains(&identity)
}
/// The words without the reader's bold and italic marks and its backslashes.
pub(super) fn words(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '*' | '_' => {}
            // The reader also escapes `|` in its tables. A cut text can end in half an escape.
            '\\' => out.extend(chars.next_if(|next| "\\*_[]`|".contains(*next))),
            _ => out.push(ch),
        }
    }
    out
}

//! Match requested brand names against DailyMed listing titles.

/// Whether a DailyMed listing title lists `brand` as one of its product brand names.
///
/// DailyMed formats titles as `<BRAND> (<GENERIC>) <FORM> ... [<LABELER>]`. The first segment
/// before `" ("` is the primary brand; shared labels repeat `<BRAND> (<GENERIC>)` after the
/// previous product's dosage form (e.g. `OZEMPIC (...) TABLET RYBELSUS (...) TABLET [...]`).
pub fn title_lists_brand(title: &str, brand: &str) -> bool {
    let asked_words: Vec<&str> = brand.split_whitespace().collect();
    if asked_words.is_empty() || biomcp_types::DrugNameMatch::identity_key(brand).is_empty() {
        return false;
    }
    let body = title.rsplit_once(" [").map_or(title, |(head, _)| head);
    // Primary brand before the first parenthesized generic name (or the whole head if none).
    let primary = body.split_once(" (").map_or(body, |(head, _)| head).trim();
    if biomcp_types::DrugNameMatch::same_identity(primary, brand) {
        return true;
    }
    // Shared-label additional brands appear immediately before `" ("` at a word boundary,
    // after a previous product's closing `")"` and dosage form.
    let mut rest = body;
    let mut first = true;
    while let Some((before, after)) = rest.split_once(" (") {
        if !first {
            let segment = before.rsplit_once(')').map_or(before, |(_, tail)| tail);
            let seg_words: Vec<&str> = segment.split_whitespace().collect();
            if seg_words.len() >= asked_words.len()
                && let Some(tail) = seg_words.get(seg_words.len() - asked_words.len()..)
                && biomcp_types::DrugNameMatch::same_identity(&tail.join(" "), brand)
            {
                return true;
            }
        }
        first = false;
        rest = after;
    }
    false
}

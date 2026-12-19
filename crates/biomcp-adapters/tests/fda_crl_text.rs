//! FDA Complete Response Letters text serving, redaction, and opening-window matching tests.
use biomcp_adapters::fda_crl::{Letter, classify_match, opening, opening_matches, to_letters};
use biomcp_types::DrugCrlMatch;
use serde_json::json;

fn convert_one(
    company_name: Option<&str>,
    company_rep: Option<&str>,
    text: &str,
) -> Result<Letter, Box<dyn std::error::Error>> {
    let payload = json!({
        "meta": {"last_updated": "2026-12-18", "results": {"skip": 0, "limit": 1, "total": 1}},
        "results": [{
            "application_number": ["NDA 999999"],
            "company_name": company_name,
            "company_rep": company_rep,
            "company_address": "100 Main St\nCity, ST 00000",
            "text": text,
        }]
    });
    let bytes = serde_json::to_vec(&payload)?;
    let mut mapped = to_letters(&bytes)?;
    mapped.value.pop().ok_or_else(|| "missing letter".into())
}

#[test]
fn fda_crl_opening_starts_after_salutation_and_collapses_whitespace() {
    let raw = "U.S. FOOD & DRUG\nGenzyme Corporation\nAttention: Brant Hamel\nDear Dr. Hamel:\n\nPlease refer to your NDA\nfor   (tolebrutinib)   tablets.\n";
    let window = opening(raw);
    assert!(
        window.starts_with("Please refer to your NDA for (tolebrutinib) tablets."),
        "opening should start right after salutation with collapsed whitespace: {window}"
    );
}

#[test]
fn fda_crl_opening_falls_back_to_start_when_salutation_missing_or_damaged() {
    let raw = "NDA 216586\nAttention: Donna Donigi Gale\nDear Donna Donigi Gale\nPlease refer to your NDA for rivoceranib.\n";
    let window = opening(raw);
    assert!(
        window.starts_with("NDA 216586"),
        "opening without usable salutation should start at beginning of text: {window}"
    );
    let doc = biodata::DocumentText::from(raw);
    assert!(
        opening_matches(Some(&doc), &["rivoceranib"]),
        "opening should still capture subject drug within first 800 chars"
    );
}

#[test]
fn fda_crl_whole_word_matching_ignores_case_and_partial_words() {
    let doc1 = biodata::DocumentText::from("for (Tolebrutinib) tablets");
    assert!(
        opening_matches(Some(&doc1), &["tolebrutinib"]),
        "case-insensitive whole word inside parentheses must match"
    );
    let doc2 = biodata::DocumentText::from("insulin-glargine injection");
    assert!(
        opening_matches(Some(&doc2), &["insulin"]),
        "hyphenated boundary must match whole word"
    );
    let doc3 = biodata::DocumentText::from("proinsulin analog");
    assert!(
        !opening_matches(Some(&doc3), &["insulin"]),
        "partial word inside another word must not match"
    );
    let doc4 = biodata::DocumentText::from("Gan & Lee\n  Insulin   lispro");
    assert!(
        opening_matches(Some(&doc4), &["insulin lispro"]),
        "multi-word match must collapse whitespace"
    );
}

#[test]
fn fda_crl_opening_window_excludes_later_mentions_and_classifies_matches()
-> Result<(), Box<dyn std::error::Error>> {
    let padding = "word ".repeat(200);
    let raw = format!(
        "Dear Dr. Carr:\nPlease refer to your NDA for elamipretide.\n{padding}Subjects also took metformin.\n"
    );
    let letter = convert_one(Some("Stealth BioTherapeutics Inc."), Some("Jim Carr"), &raw)?;
    assert!(
        opening_matches(letter.text.as_ref(), &["elamipretide"]),
        "subject drug in opening must match"
    );
    assert!(
        !opening_matches(letter.text.as_ref(), &["metformin"]),
        "later mention past 800 chars must not match opening"
    );
    assert_eq!(
        classify_match(&letter.header, letter.text.as_ref(), &["metformin"]),
        Some(DrugCrlMatch::LaterText),
        "later-only mention must classify as later-text"
    );
    assert_eq!(
        classify_match(
            &letter.header,
            letter.text.as_ref(),
            &["Stealth BioTherapeutics"]
        ),
        Some(DrugCrlMatch::Company),
        "company match outside opening must classify as company"
    );
    assert_eq!(
        classify_match(
            &letter.header,
            letter.text.as_ref(),
            &["other", "elamipretide"]
        ),
        Some(DrugCrlMatch::Opening),
        "any widened name in opening must classify as opening"
    );
    assert_eq!(
        classify_match(&letter.header, letter.text.as_ref(), &[]),
        None,
        "empty name list must carry no match mark"
    );
    Ok(())
}

#[test]
fn fda_crl_serve_starts_after_salutation_and_omits_address_block()
-> Result<(), Box<dyn std::error::Error>> {
    let raw = "U.S. FOOD & DRUG\nGenzyme Corporation\nAttention: Brant Hamel, PhD, RAC\n100 Morris St.\nMorristown, NJ 07960\nDear Dr. Hamel:\n\nPlease refer to your new drug application (NDA) for tolebrutinib.\n";
    let letter = convert_one(
        Some("Genzyme Corporation"),
        Some("Brant Hamel, PhD, RAC"),
        raw,
    )?;
    let text = letter.text.as_ref().ok_or("missing served text")?.as_str();
    assert!(
        letter.address_omitted,
        "usable salutation must mark address block omitted"
    );
    assert!(
        text.starts_with("Please refer to your new drug application"),
        "served text must begin right after salutation line: {text}"
    );
    assert!(
        !text.contains("Brant Hamel") && !text.contains("100 Morris"),
        "served text must drop representative name and address"
    );
    Ok(())
}

#[test]
fn fda_crl_serve_handles_comma_and_scanned_punct_salutations()
-> Result<(), Box<dyn std::error::Error>> {
    for salutation in [
        "Dear Dr. Hensley,",
        "Dear Mr. Tomsky:\"",
        "Dear Ms. Mitta:1",
        "Dear: Young-Sil (Anna) Yim:",
    ] {
        let raw = format!(
            "Attention: Example Rep\n123 Main St\n{salutation}\nPlease refer to your BLA.\n"
        );
        let letter = convert_one(None, Some("Example Rep"), &raw)?;
        let text = letter.text.as_ref().ok_or("missing served text")?.as_str();
        assert!(
            letter.address_omitted,
            "salutation {salutation:?} should be recognized"
        );
        assert_eq!(
            text, "Please refer to your BLA.\n",
            "salutation {salutation:?} should cut right before body"
        );
    }
    Ok(())
}

#[test]
fn fda_crl_serve_cuts_attention_to_please_refer_when_salutation_is_damaged()
-> Result<(), Box<dyn std::error::Error>> {
    let raw_gale = "NDA 216586\nElevar Therapeutics, Inc.\n\nAttention: Donna Donigi Gale\nOne Bridge Plaza, Suite 850\nFort Lee, NJ 07024\n\nDear Donna Donigi Gale\n(b) (4)\n\nPlease refer to your New drug application (NDA) for rivoceranib.\n";
    let letter = convert_one(None, Some("Donna Donigi Gale"), raw_gale)?;
    let text = letter.text.as_ref().ok_or("missing served text")?.as_str();
    assert!(
        letter.address_omitted,
        "damaged salutation with Attention and Please refer must omit address block"
    );
    assert!(
        !text.contains("Donna Donigi Gale") && !text.contains("One Bridge Plaza"),
        "fallback cut must drop representative name and address: {text}"
    );
    assert!(
        text.contains("Please refer to your New drug application"),
        "fallback cut must keep body starting at Please refer"
    );

    let raw_bang = "BL 125743\nGreen Cross Corporation\nAttention: (b) (4)\nDear! (b) (4)\nPlease refer to your BLA for ALYGLO.\n";
    let bang_letter = convert_one(None, Some("(b) (4)"), raw_bang)?;
    let bang_text = bang_letter
        .text
        .as_ref()
        .ok_or("missing served text")?
        .as_str();
    assert!(
        bang_letter.address_omitted,
        "Dear! (b) (4) must fall back to Attention..Please refer cut"
    );
    assert!(
        !bang_text.contains("Dear!"),
        "fallback cut must drop damaged Dear! line"
    );
    Ok(())
}

#[test]
fn fda_crl_serve_returns_whole_text_when_neither_salutation_nor_attention_cut_applies()
-> Result<(), Box<dyn std::error::Error>> {
    let raw = "Summary notice without salutation or attention block.\nBody continues.\n";
    let letter = convert_one(None, None, raw)?;
    let text = letter.text.as_ref().ok_or("missing served text")?.as_str();
    assert!(
        !letter.address_omitted,
        "whole text fallback must not claim address was omitted"
    );
    assert_eq!(text, raw, "whole text fallback must preserve original text");
    Ok(())
}

#[test]
fn fda_crl_serve_redacts_repeated_company_rep_and_ignores_bogus_values()
-> Result<(), Box<dyn std::error::Error>> {
    let raw = "Attention: Jim Sesic\n2380 Conejo Spectrum Street\nDear Jim Sesic:\nPlease refer to your BLA.\n\nPage 2 — STN BL 125745/0 — Jim Sesic\n\nDetails with (b) (4) redacted.\n";
    let letter = convert_one(None, Some("Jim Sesic"), raw)?;
    let text = letter.text.as_ref().ok_or("missing served text")?.as_str();
    assert!(
        !text.contains("Jim Sesic"),
        "repeated company_rep must be replaced: {text}"
    );
    assert!(
        text.contains("Page 2 — STN BL 125745/0 — [name left out]"),
        "repeated company_rep must become [name left out]: {text}"
    );

    let bogus_short = convert_one(
        None,
        Some("a"),
        "Dear Dr. a:\nPlease refer to a new application.\n",
    )?;
    let short_text = bogus_short
        .text
        .as_ref()
        .ok_or("missing served text")?
        .as_str();
    assert!(
        short_text.contains("a new application"),
        "single-letter OCR company_rep must not corrupt letter text: {short_text}"
    );

    let bogus_foia = convert_one(
        None,
        Some("(b) (4)"),
        "Dear Dr. Smith:\nPlease refer to your (b) (4) submission.\n",
    )?;
    let foia_text = bogus_foia
        .text
        .as_ref()
        .ok_or("missing served text")?
        .as_str();
    assert!(
        foia_text.contains("(b) (4)"),
        "FOIA redaction marker in company_rep must not be replaced: {foia_text}"
    );
    Ok(())
}

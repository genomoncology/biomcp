//! Shape checks: an earlier refusal survives a clean ClinicalTrials.gov page (synthetic page),
//! and which letter cases an exact condition search adds.
use super::condition::case_spellings;
use super::{apply_page, ctgov, empty};
use biodata::Text;
use biomcp_types::TrialSearch;

type Check = Result<(), Box<dyn std::error::Error>>;

#[test]
fn earlier_refusal_survives_a_clean_page() -> Check {
    let query: TrialSearch = serde_json::from_str(r#"{"query":"melanoma"}"#)?;
    let mut outcome = empty(&query);
    outcome.dropped = true;
    let page = ctgov::SearchPage {
        refusals: biomcp_adapters::Refusal::None,
        received: 0,
        items: Vec::new(),
        problems: Vec::new(),
        condition_word_mismatch: false,
        gene_contexts: Vec::new(),
        codon_only: Vec::new(),
        codon_error: None,
        total: Some(0),
        count_error: None,
        count_request: None,
        next: None,
    };
    apply_page(&query, &query, false, None, &mut outcome, page);
    assert!(outcome.dropped, "a clean page cleared an earlier refusal");
    Ok(())
}

fn texts(values: &[&str]) -> Result<Vec<Text>, Box<dyn std::error::Error>> {
    Ok(values
        .iter()
        .map(|value| Text::new(value))
        .collect::<Result<_, _>>()?)
}

#[test]
fn one_condition_adds_its_letter_cases() -> Check {
    let (spellings, capped) = case_spellings(&texts(&["breast cancer"])?, &[]);
    let wanted = texts(&["breast cancer", "Breast Cancer", "Breast cancer"])?;
    assert_eq!(spellings.as_ref(), wanted.as_slice(), "letter cases");
    assert!(!capped, "nothing was left out");
    Ok(())
}

#[test]
fn the_condition_limit_says_a_letter_case_was_left_out() -> Check {
    let (spellings, capped) = case_spellings(&texts(&["breast cancer", "lung cancer"])?, &[]);
    assert_eq!(spellings.len(), 5, "one search takes five conditions");
    assert!(capped, "\"Lung cancer\" was left out");
    Ok(())
}

#[test]
fn a_word_in_capitals_keeps_them() -> Check {
    for typed in ["ALL", "AS", "AIDS"] {
        let (spellings, capped) = case_spellings(&texts(&[typed])?, &[]);
        assert_eq!(spellings.as_ref(), texts(&[typed])?.as_slice(), "{typed}");
        assert!(!capped, "{typed}: nothing was left out");
    }
    let (spellings, _) = case_spellings(&texts(&["HIV infections"])?, &[]);
    let wanted = texts(&["HIV infections", "HIV Infections"])?;
    assert_eq!(
        spellings.as_ref(),
        wanted.as_slice(),
        "HIV stays in capitals"
    );
    Ok(())
}

fn outcome(
    kind: Option<&str>,
    title: &str,
    time_frame: Option<&str>,
) -> Result<biomcp_types::TrialResultRecord, Box<dyn std::error::Error>> {
    let mut fields = Vec::new();
    if let Some(kind) = kind {
        fields.push(format!("\"type\":{}", serde_json::to_string(kind)?));
    }
    fields.push(format!("\"title\":{}", serde_json::to_string(title)?));
    if let Some(time_frame) = time_frame {
        fields.push(format!(
            "\"timeFrame\":{}",
            serde_json::to_string(time_frame)?
        ));
    }
    let body = format!("{{{}}}", fields.join(","));
    Ok(biomcp_types::TrialResultRecord::Outcome(
        serde_json::from_str(&body)?,
    ))
}

#[test]
fn primary_outcomes_precede_secondary_and_other_outcomes() -> Check {
    use super::get::page::results::rows;
    use biomcp_types::{TrialGet, TrialResultRecord, TrialSection};

    let query: TrialGet =
        serde_json::from_str(r#"{"input":["NCT02623699"],"section":["results"]}"#)?;
    let input = vec![
        outcome(Some("SECONDARY"), "Sec A", Some("Week 12"))?,
        outcome(Some("OTHER_PRE_SPECIFIED"), "Other A", None)?,
        outcome(Some("PRIMARY"), "Prim A", Some("Week 28"))?,
        outcome(Some("SECONDARY"), "Sec B", Some("Week 24"))?,
        outcome(Some("PRIMARY"), "Prim B", Some("Week 52"))?,
        TrialResultRecord::FlowGroup(serde_json::from_str(r#"{"id":"FG000","title":"Arm 1"}"#)?),
    ];
    let ordered = rows(&query, TrialSection::Results, &input);
    let titles: Vec<Option<&str>> = ordered
        .iter()
        .map(|r| match r {
            TrialResultRecord::Outcome(o) => o.title.as_deref(),
            TrialResultRecord::FlowGroup(g) => g.title.as_deref(),
            _ => None,
        })
        .collect();
    assert_eq!(
        titles,
        vec![
            Some("Prim A"),
            Some("Prim B"),
            Some("Sec A"),
            Some("Sec B"),
            Some("Other A"),
            Some("Arm 1"),
        ],
        "primary outcomes must come before secondary, other, and non-outcome records"
    );
    Ok(())
}

#[test]
fn remaining_outcomes_caps_by_count_and_bytes() -> Check {
    use super::get::page::results::{
        REMAINING_OUTCOMES_BYTES, REMAINING_OUTCOMES_CAP, remaining_outcomes,
    };

    let mut tail = Vec::new();
    for i in 0..25 {
        tail.push(outcome(
            Some(if i < 3 { "PRIMARY" } else { "SECONDARY" }),
            &format!("Outcome {i}"),
            Some("Week 28"),
        )?);
    }
    let (summary, _) = remaining_outcomes(&tail, REMAINING_OUTCOMES_BYTES)?
        .ok_or("expected remaining outcomes")?;
    assert_eq!(summary.total, 25, "total remaining outcomes");
    assert_eq!(summary.items.len(), REMAINING_OUTCOMES_CAP, "count cap");
    assert_eq!(summary.not_listed, 5, "count left over");

    let (small, bytes) = remaining_outcomes(&tail, 250)?.ok_or("expected byte-capped outcomes")?;
    assert!(
        small.items.len() < REMAINING_OUTCOMES_CAP,
        "byte budget should stop before count cap"
    );
    assert!(bytes <= 300, "serialized bytes stay close to budget");
    assert_eq!(
        small.items.len() as u32 + small.not_listed,
        small.total,
        "listed + not_listed == total"
    );
    Ok(())
}

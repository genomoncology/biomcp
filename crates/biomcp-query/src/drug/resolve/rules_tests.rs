//! The 1431 review's rules for a failed name read and a combination's reason, and the 1433
//! rule for ingredient names a product row runs together.
use super::combination::{as_records_name, line_note, unjoined};
use super::named::unfinished;
use biomcp_types::Reason;

/// A read cut off mid-body is a bad reply, not a deadline, and still settles nothing (1431
/// review); only MyChem's refusal of the query or its definite miss answers for the name.
#[test]
fn only_an_answer_for_the_input_lets_another_source_read_the_brand() {
    for why in [
        Reason::DeadlineExceeded,
        Reason::RateLimited,
        Reason::LocalQuota,
        Reason::Unavailable,
        Reason::BadReply,
        Reason::Tls,
        Reason::Proxy,
        Reason::ReplayMiss,
    ] {
        assert!(unfinished(why), "{why:?}");
    }
    assert!(!unfinished(Reason::Rejected));
    assert!(!unfinished(Reason::NotFound));
}

/// Theraflu's eight sets, whose saved replies left the product-line case for smaller brands
/// of two sets (1431), still show five and count the rest.
#[test]
fn a_line_of_more_than_five_sets_shows_five_and_counts_the_rest() {
    let sets: Vec<Vec<String>> = (1..=8)
        .map(|n| vec![format!("drug{n}"), "acetaminophen".to_owned()])
        .collect();
    let note = line_note("Theraflu", &sets);
    assert!(note.starts_with(
        "MyChem lists products sold as Theraflu with 8 different sets of ingredients \
         (drug1 and acetaminophen; drug2 and acetaminophen; drug3 and acetaminophen; \
         drug4 and acetaminophen; drug5 and acetaminophen; and 3 more), and none"
    ));
    assert!(!line_note("Akynzeo", &sets[..2]).contains("more"));
}

/// Norco's product rows say "Hydrocodone/APAP"; the records they are filed under are
/// hydrocodone's and acetaminophen's, so the reason names acetaminophen, not apap.
#[test]
fn an_abbreviated_component_takes_the_name_of_the_one_record_left() {
    fn owned(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }
    let apap = owned(&["apap"]);
    assert_eq!(
        as_records_name(
            owned(&["apap", "hydrocodone"]),
            &owned(&["Acetaminophen", "Hydrocodone bitartrate"]),
            &apap
        ),
        owned(&["acetaminophen", "hydrocodone"])
    );
    // A record of another drug, or a count that differs, renames nothing.
    assert_eq!(
        as_records_name(
            owned(&["apap", "hydrocodone"]),
            &owned(&["Hydrocodone"]),
            &apap
        ),
        owned(&["apap", "hydrocodone"])
    );
    assert_eq!(
        as_records_name(
            owned(&["budesonide", "formoterol"]),
            &owned(&["Budesonide", "Formoterol fumarate"]),
            &apap
        ),
        owned(&["budesonide", "formoterol"])
    );
    // A name the rows spell out keeps it, though its record is named otherwise.
    assert_eq!(
        as_records_name(
            owned(&["aspirin", "butalbital", "caffeine"]),
            &owned(&["Acetylsalicylic acid", "Butalbital", "Caffeine"]),
            &apap
        ),
        owned(&["aspirin", "butalbital", "caffeine"])
    );
}

/// A drug's name of several words is one name, whatever records were read: the rule that
/// splits Exforge HCT's "amlodipine valsartan" must never break one up. This table holds the
/// shapes no small saved reply covers: a name whose words are each a record's own, a run only
/// partly made of record names, and a mineral salt.
#[test]
fn only_a_run_of_record_names_splits_and_a_name_of_several_words_never_does() {
    fn owned(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }
    let split = |parts: &[&str], records: &[&str]| unjoined(owned(parts), &owned(records));
    let arbs = ["Valsartan", "Hydrochlorothiazide", "Amlodipine"];
    assert_eq!(
        split(&["amlodipine valsartan", "hydrochlorothiazide"], &arbs),
        owned(&["amlodipine", "valsartan", "hydrochlorothiazide"])
    );
    // A salt form counts as its parent's record, and keeps its words together.
    assert_eq!(
        split(&["amlodipine besylate valsartan"], &arbs),
        owned(&["amlodipine besylate", "valsartan"])
    );
    // One word that is no record's name leaves the part whole.
    assert_eq!(
        split(&["amlodipine olmesartan medoxomil"], &arbs),
        owned(&["amlodipine olmesartan medoxomil"])
    );
    for (name, records) in [
        ("insulin glargine", vec!["Insulin glargine", "Lixisenatide"]),
        ("insulin glargine", vec!["Insulin", "Lixisenatide"]),
        // The whole name is a record's own, though each word is another record's too.
        (
            "insulin glargine",
            vec!["Insulin", "Glargine", "Insulin glargine"],
        ),
        ("sodium chloride", vec!["Sodium chloride", "Potassium"]),
        ("folic acid", vec!["Folic acid", "Cyanocobalamin"]),
        ("folic acid", vec!["Cyanocobalamin"]),
        ("ferrous sulfate", vec!["Ferrous sulfate", "Folic acid"]),
    ] {
        assert_eq!(split(&[name], &records), owned(&[name]), "{records:?}");
    }
}

/// Every supported form uses the same final decision, even on a native hit.
mod coverage {
    use crate::drug::aliases::gate::{Basis, Name, finish_with};
    use crate::status;
    use biodata::Text;
    use biomcp_types::{
        DrugCard, DrugGet, DrugSearch, DrugSection, DrugSource, ReplyBody, SourceStatus, Status,
    };

    const SOURCES: [DrugSource; 7] = [
        DrugSource::WhoPq,
        DrugSource::WhoEml,
        DrugSource::Mychem,
        DrugSource::Chembl,
        DrugSource::Opentargets,
        DrugSource::Civic,
        DrugSource::Ddinter,
    ];

    #[test]
    fn drug_name_gate_crosses_sources_and_question_forms() -> Result<(), String> {
        for selected in SOURCES {
            for (input, basis, parts) in [
                (
                    biodata::text!("Synthroid"),
                    Basis::Current,
                    vec!["levothyroxine sodium"],
                ),
                (
                    biodata::text!("Entresto"),
                    Basis::Current,
                    vec!["sacubitril", "valsartan"],
                ),
                (
                    biodata::text!("Levolet"),
                    Basis::Missing,
                    vec!["levothyroxine sodium"],
                ),
                (biodata::text!("Kaletra"), Basis::Unavailable, vec![]),
            ] {
                let search = DrugSearch::named(input.clone(), selected, 1)
                    .map_err(|e| format!("{selected} {e:?}"))?;
                let get = DrugGet::named(input.clone(), selected)
                    .map_err(|e| format!("{selected} {e:?}"))?;
                let check = |gets: &[DrugGet], search: Option<&DrugSearch>, shape: &str| {
                    verify(&get, basis, &parts, gets, search, shape);
                };
                forms(&get, &search, check)?;
            }
        }
        Ok(())
    }

    #[test]
    fn drug_name_gate_never_completes_products_without_a_directory() -> Result<(), String> {
        for name in [
            biodata::text!("Yasmin"),
            biodata::text!("Glucophage"),
            biodata::text!("Symbicort"),
            biodata::text!("Anoro Ellipta"),
        ] {
            directory_matrix(&name, false)?;
        }
        Ok(())
    }

    #[test]
    fn drug_name_gate_leaves_substances_unchanged_even_on_a_miss() -> Result<(), String> {
        for name in [
            biodata::text!("aspirin"),
            biodata::text!("insulin"),
            biodata::text!("sotorasib"),
            biodata::text!("albuterol sulfate"),
        ] {
            directory_matrix(&name, true)?;
        }
        Ok(())
    }

    fn directory_matrix(input: &Text, substance: bool) -> Result<(), String> {
        use biomcp_types::{Reason, Source};
        for selected in SOURCES {
            let get = DrugGet::named(input.clone(), selected).map_err(|e| format!("{e:?}"))?;
            let search =
                DrugSearch::named(input.clone(), selected, 1).map_err(|e| format!("{e:?}"))?;
            let check = |gets: &[DrugGet], request: Option<&DrugSearch>, shape: &str| {
                for state in [
                    SourceStatus::Failed(Some(Reason::RateLimited)),
                    SourceStatus::Failed(Some(Reason::DeadlineExceeded)),
                    SourceStatus::Skipped(Some(Reason::Disabled)),
                    SourceStatus::Ok,
                ] {
                    for initial in [Status::Complete, Status::Absent] {
                        let mut reads = 0;
                        let mut outs: Vec<_> = (0..gets.len().max(1))
                            .map(|_| {
                                let mut out =
                                    status::empty(DrugCard::into_reply(get.clone(), None));
                                status::restored(&mut out, initial);
                                out.sources.push(biomcp_adapters::registry::outcome(
                                    selected.source(),
                                    SourceStatus::Ok,
                                ));
                                out.next.push(crate::next::Step::run(
                                    biomcp_types::StepKind::Disambiguate,
                                    &[selected.source()],
                                    biomcp_types::Request::SearchDrug(search.clone()),
                                    false,
                                ));
                                out
                            })
                            .collect();
                        let before = format!("{outs:?}");
                        finish_with(gets, request, &mut outs, |typed, _, evidence| {
                            Name::settle(
                                typed,
                                typed != input || substance,
                                initial == Status::Complete,
                                || {
                                    reads += 1;
                                    evidence.sources.push(biomcp_adapters::registry::outcome(
                                        Source::Ndc,
                                        state,
                                    ));
                                    let basis = if state == SourceStatus::Ok {
                                        Basis::Missing
                                    } else {
                                        Basis::Unavailable
                                    };
                                    Name::new(typed, basis, vec![])
                                },
                            )
                        });
                        let case = format!("{selected} {shape} {input} {state:?} {initial:?}");
                        if substance {
                            assert_eq!(reads, 0, "{case}");
                            assert_eq!(format!("{outs:?}"), before, "{case}");
                        } else {
                            assert_eq!(reads, 1, "{case}");
                            for out in outs {
                                if state == SourceStatus::Ok {
                                    assert_eq!(out.status(), initial, "{case}");
                                } else {
                                    assert_eq!(out.status(), Status::Partial, "{case}");
                                    assert!(out.sources.iter().any(|r| r.notices.iter().any(|n| matches!(n, biomcp_types::SourceNotice::RequestGuidance { message, .. } if message.contains("other ingredients")))), "{case}");
                                }
                            }
                        }
                    }
                }
            };
            forms(&get, &search, check)?;
        }
        Ok(())
    }

    fn forms(
        get: &DrugGet,
        search: &DrugSearch,
        check: impl Fn(&[DrugGet], Option<&DrugSearch>, &str),
    ) -> Result<(), String> {
        let selected = get.source();
        let input = get.input();
        check(&[], Some(search), "search");
        check(std::slice::from_ref(get), None, "get");
        if let [first, second, ..] = selected.sections() {
            let section = |s| get.for_section(s).map_err(|e| format!("{selected} {e:?}"));
            check(&[section(*first)?, section(*second)?], None, "sections");
        }
        if selected == DrugSource::Ddinter {
            let other: Text = biodata::text!("Crizotinib");
            let left = get
                .for_section(DrugSection::Interactions)
                .and_then(|q| q.for_ingredient(other.clone(), true))
                .map_err(|e| format!("{e:?}"))?;
            let right = left
                .for_ingredient(other, false)
                .and_then(|q| q.for_ingredient(input.clone(), true))
                .map_err(|e| format!("{e:?}"))?;
            check(&[left], None, "left");
            check(&[right], None, "right");
        }

        Ok(())
    }

    fn verify(
        get: &DrugGet,
        basis: Basis,
        parts: &[&str],
        gets: &[DrugGet],
        search: Option<&DrugSearch>,
        shape: &str,
    ) {
        let selected = get.source();
        let input = get.input();
        let single = basis == Basis::Current && parts.len() == 1;
        for initial in [Status::Complete, Status::Absent] {
            let mut outcomes: Vec<_> = (0..gets.len().max(1))
                .map(|_| {
                    let mut out = status::empty(DrugCard::into_reply(get.clone(), None));
                    status::restored(&mut out, initial);
                    out.sources.push(biomcp_adapters::registry::outcome(
                        selected.source(),
                        SourceStatus::Ok,
                    ));
                    out
                })
                .collect();
            let mut reads = 0;
            finish_with(gets, search, &mut outcomes, |typed, _, _| {
                if typed == input {
                    reads += 1;
                }
                let basis = if typed == input { basis } else { Basis::Own };
                Name::new(typed, basis, parts.iter().map(|n| n.to_string()).collect())
            });
            assert_eq!(reads, 1, "{selected} {shape} {input}: resolve once");
            for out in outcomes {
                assert_eq!(
                    out.status(),
                    if single { initial } else { Status::Partial },
                    "{selected} {shape} {input} {initial:?}"
                );
                assert!(
                    out.sources.iter().any(|row| !row.notices.is_empty()),
                    "{selected} {shape} {input}: explain"
                );
                if !single && !parts.is_empty() {
                    assert_eq!(
                        out.next.len(),
                        parts.len(),
                        "{selected} {shape} {input}: missing calls"
                    );
                }
            }
        }
    }
}

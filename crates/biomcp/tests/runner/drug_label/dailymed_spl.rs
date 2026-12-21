//! DailyMed SPL fallback for vaccine and DailyMed-only labels openFDA lacks (1600).
use super::{dailymed, environment};
use crate::runner::{
    configuration::invoke,
    http::Server,
    launch::Environment,
    mcp::{exchange_with_globals, request},
    network_stub::Stub,
    transcript::trial as transcript_trial,
};
use libtest_mimic::Trial;
use serde_json::{Value, json};

type Check = Result<(), String>;

const ABRYSVO_SET: &str = "be18292e-b1a2-4815-a0ed-003efaa6bea3";
const SHINGRIX_SET: &str = "0280849d-5c78-4a9d-8941-4eab429f6bd8";
const SHINGRIX_REPACK_1: &str = "c46e8702-5680-462b-a093-0c7720f77020";
const SHINGRIX_REPACK_2: &str = "e9ba0102-8cbb-4c4c-810e-292119095a8a";
const AREXVY_SET: &str = "1e50f275-002e-413f-a840-66ee3cb3740c";
const GARDASIL_SET: &str = "30952400-0572-4431-9150-3a41affffb9a";
const GARDASIL_9_SET: &str = "a21f4f4b-b891-4f25-b747-cb9ec7d865d6";
const ORDINARY_SET: &str = "33333333-3333-4333-8333-333333333333";
const OPENFDA_NOT_FOUND: &str = r#"{"error":{"code":"NOT_FOUND","message":"No matches found!"}}"#;

pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript_trial("drug-label/dailymed-abrysvo-and-shingrix", || {
            abrysvo_shingrix_and_kit().map_err(Into::into)
        }),
        transcript_trial("drug-label/dailymed-failing-and-ordinary", || {
            failing_and_ordinary().map_err(Into::into)
        }),
        transcript_trial("drug-label/dailymed-hosted-mode", || {
            hosted_mode().map_err(Into::into)
        }),
    ]
}

fn abrysvo_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<document xmlns="urn:hl7-org:v3">
  <id root="c3db32ba-8a3e-47d3-9dde-26a65f7bd0c0"/>
  <code code="53404-0" codeSystem="2.16.840.1.113883.6.1" displayName="VACCINE LABEL"/>
  <effectiveTime value="20260714"/>
  <setId root="be18292e-b1a2-4815-a0ed-003efaa6bea3"/>
  <versionNumber value="15"/>
  <component><structuredBody>
    <component><section>
      <code code="48780-1" codeSystem="2.16.840.1.113883.6.1" displayName="SPL product data elements section"/>
      <subject><manufacturedProduct>
        <manufacturedProduct>
          <code code="0069-0344" codeSystem="2.16.840.1.113883.6.69"/>
          <name>Abrysvo</name>
          <formCode code="C47916" displayName="KIT"/>
          <asEntityWithGeneric><genericMedicine><name>Respiratory Syncytial Virus Vaccine</name></genericMedicine></asEntityWithGeneric>
          <part>
            <partProduct>
              <name>Abrysvo</name>
              <asEntityWithGeneric><genericMedicine><name>Respiratory Syncytial Virus Vaccine</name></genericMedicine></asEntityWithGeneric>
            </partProduct>
            <subjectOf><approval><id extension="BLA125769" root="2.16.840.1.113883.3.150"/></approval></subjectOf>
            <consumedIn><substanceAdministration><routeCode code="C28161" displayName="INTRAMUSCULAR"/></substanceAdministration></consumedIn>
          </part>
          <part>
            <partProduct>
              <name>Diluent Syringe for Abrysvo</name>
              <asEntityWithGeneric><genericMedicine><name>Sterile Water Diluent</name></genericMedicine></asEntityWithGeneric>
            </partProduct>
            <subjectOf><approval><id extension="BLA125769" root="2.16.840.1.113883.3.150"/></approval></subjectOf>
            <consumedIn><substanceAdministration><routeCode code="C28161" displayName="INTRAMUSCULAR"/></substanceAdministration></consumedIn>
          </part>
        </manufacturedProduct>
        <subjectOf><approval><id extension="BLA125769" root="2.16.840.1.113883.3.150"/></approval></subjectOf>
      </manufacturedProduct></subject>
    </section></component>
    <component><section>
      <code code="43683-2" displayName="RECENT MAJOR CHANGES SECTION"/>
      <excerpt><highlight><text><table><tbody><tr><td>Warnings and Precautions, Guillain-Barré Syndrome (5.1)</td><td>1/2025</td></tr></tbody></table></text></highlight></excerpt>
    </section></component>
    <component><section>
      <code code="34067-9" displayName="INDICATIONS &amp; USAGE SECTION"/>
      <title>1 INDICATIONS AND USAGE</title>
      <text><paragraph>ABRYSVO is a vaccine indicated for active immunization of pregnant individuals at 32 through 36 weeks gestational age.</paragraph></text>
    </section></component>
    <component><section>
      <code code="43685-7" displayName="WARNINGS AND PRECAUTIONS SECTION"/>
      <title>5 WARNINGS AND PRECAUTIONS</title>
      <component><section>
        <code code="42229-5" displayName="SPL UNCLASSIFIED SECTION"/>
        <title>5.1 Guillain-Barré Syndrome</title>
        <text><paragraph>The results of a postmarketing observational study suggest an increased risk of Guillain&#x2011;Barré syndrome (GBS) during the 42 days following vaccination with ABRYSVO [see Adverse Reactions (6.2)].</paragraph></text>
      </section></component>
      <component><section>
        <code code="42229-5" displayName="SPL UNCLASSIFIED SECTION"/>
        <title>5.2 Potential Risk of Preterm Birth</title>
        <text><paragraph>A numerical imbalance in preterm births in ABRYSVO recipients was observed compared to placebo recipients.</paragraph></text>
      </section></component>
    </section></component>
    <component><section>
      <code code="34084-4" displayName="ADVERSE REACTIONS SECTION"/>
      <title>6 ADVERSE REACTIONS</title>
      <component><section>
        <title>6.1 Clinical Trials</title>
        <text><table><tbody>
          <tr><td>6.2</td><td>Severe</td></tr>
          <tr><td>6.2</td><td>Severe</td></tr>
        </tbody></table></text>
      </section></component>
      <component><section>
        <code code="90375-7" displayName="POSTMARKETING EXPERIENCE SECTION"/>
        <title>6.2 Postmarketing Experience</title>
        <text><paragraph>Guillain-Barré syndrome was assessed in a postmarketing observational study.</paragraph></text>
      </section></component>
    </section></component>
  </structuredBody></component>
</document>"#
}

fn shingrix_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<document xmlns="urn:hl7-org:v3">
  <id root="844a535e-3d0e-46fe-b672-10605bedbb71"/>
  <code code="53404-0" codeSystem="2.16.840.1.113883.6.1" displayName="VACCINE LABEL"/>
  <effectiveTime value="20260831"/>
  <setId root="0280849d-5c78-4a9d-8941-4eab429f6bd8"/>
  <versionNumber value="24"/>
  <component><structuredBody>
    <component><section>
      <code code="48780-1" displayName="SPL product data elements section"/>
      <subject><manufacturedProduct>
        <manufacturedProduct>
          <code code="58160-823" codeSystem="2.16.840.1.113883.6.69"/>
          <name>Shingrix</name>
          <formCode code="C47916" displayName="KIT"/>
          <asEntityWithGeneric><genericMedicine><name>Zoster Vaccine Recombinant, Adjuvanted</name></genericMedicine></asEntityWithGeneric>
          <part>
            <partProduct><name>Shingrix</name></partProduct>
            <subjectOf><approval><id extension="BLA125614" root="2.16.840.1.113883.3.150"/></approval></subjectOf>
            <consumedIn><substanceAdministration><routeCode code="C28161" displayName="INTRAMUSCULAR"/></substanceAdministration></consumedIn>
          </part>
          <part>
            <partProduct><name>AS01b</name></partProduct>
            <subjectOf><approval><id extension="BLA125614" root="2.16.840.1.113883.3.150"/></approval></subjectOf>
            <consumedIn><substanceAdministration><routeCode code="C28161" displayName="INTRAMUSCULAR"/></substanceAdministration></consumedIn>
          </part>
        </manufacturedProduct>
        <subjectOf><approval><id extension="BLA125614" root="2.16.840.1.113883.3.150"/></approval></subjectOf>
      </manufacturedProduct></subject>
    </section></component>
    <component><section>
      <code code="34067-9" displayName="INDICATIONS &amp; USAGE SECTION"/>
      <title>1 INDICATIONS AND USAGE</title>
      <text><paragraph>SHINGRIX is a vaccine indicated for prevention of herpes zoster (shingles) in adults aged 50 years and older.</paragraph></text>
    </section></component>
    <component><section>
      <code code="43685-7" displayName="WARNINGS AND PRECAUTIONS SECTION"/>
      <title>5 WARNINGS AND PRECAUTIONS</title>
      <component><section>
        <code code="42229-5" displayName="SPL UNCLASSIFIED SECTION"/>
        <title>5.2 Guillain-Barré Syndrome (GBS)</title>
        <text><paragraph>In postmarketing observational studies, an increased risk of Guillain&#x2011;Barré syndrome has been observed during the 42 days following vaccination with SHINGRIX.</paragraph></text>
      </section></component>
    </section></component>
    <component><section>
      <code code="34084-4" displayName="ADVERSE REACTIONS SECTION"/>
      <title>6 ADVERSE REACTIONS</title>
      <text><paragraph>Injection-site pain, myalgia, and fatigue were the most common adverse reactions.</paragraph></text>
    </section></component>
  </structuredBody></component>
</document>"#
}

fn arexvy_kit_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<document xmlns="urn:hl7-org:v3">
  <id root="ed295307-eb7c-42c3-80a2-080a316c8954"/>
  <code code="53404-0" codeSystem="2.16.840.1.113883.6.1" displayName="VACCINE LABEL"/>
  <effectiveTime value="20260727"/>
  <setId root="1e50f275-002e-413f-a840-66ee3cb3740c"/>
  <versionNumber value="13"/>
  <component><structuredBody>
    <component><section>
      <code code="48780-1" displayName="SPL product data elements section"/>
      <subject><manufacturedProduct>
        <manufacturedProduct>
          <code code="58160-848" codeSystem="2.16.840.1.113883.6.69"/>
          <name>Arexvy</name>
          <formCode code="C47916" displayName="KIT"/>
          <asEntityWithGeneric><genericMedicine><name>Respiratory Syncytial Virus Vaccine Recombinant, Adjuvanted</name></genericMedicine></asEntityWithGeneric>
          <part>
            <partProduct><name>RSVPreF3 Lyophilized Antigen</name></partProduct>
            <subjectOf><approval><id extension="BLA125775" root="2.16.840.1.113883.3.150"/></approval></subjectOf>
            <consumedIn><substanceAdministration><routeCode code="C28161" displayName="INTRAMUSCULAR"/></substanceAdministration></consumedIn>
          </part>
          <part>
            <partProduct><name>AS01E Adjuvant Suspension</name></partProduct>
            <subjectOf><approval><id extension="BLA125775" root="2.16.840.1.113883.3.150"/></approval></subjectOf>
            <consumedIn><substanceAdministration><routeCode code="C28161" displayName="INTRAMUSCULAR"/></substanceAdministration></consumedIn>
          </part>
        </manufacturedProduct>
        <subjectOf><approval><id extension="BLA125775" root="2.16.840.1.113883.3.150"/></approval></subjectOf>
      </manufacturedProduct></subject>
    </section></component>
    <component><section>
      <code code="34067-9" displayName="INDICATIONS &amp; USAGE SECTION"/>
      <title>1 INDICATIONS AND USAGE</title>
      <text><paragraph>AREXVY is a vaccine indicated for active immunization for the prevention of lower respiratory tract disease caused by RSV.</paragraph></text>
    </section></component>
  </structuredBody></component>
</document>"#
}

fn gardasil_xml() -> &'static str {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<document xmlns="urn:hl7-org:v3">
  <id root="44444444-4444-4444-8444-444444444444"/>
  <code code="53404-0" codeSystem="2.16.840.1.113883.6.1" displayName="VACCINE LABEL"/>
  <effectiveTime value="20261023"/>
  <setId root="30952400-0572-4431-9150-3a41affffb9a"/>
  <versionNumber value="33"/>
  <component><structuredBody>
    <component><section>
      <code code="48780-1" displayName="SPL product data elements section"/>
      <subject><manufacturedProduct>
        <manufacturedProduct>
          <name>GARDASIL</name>
          <asEntityWithGeneric><genericMedicine><name>Human Papillomavirus Quadrivalent Vaccine</name></genericMedicine></asEntityWithGeneric>
        </manufacturedProduct>
        <subjectOf><approval><id extension="BLA125126" root="2.16.840.1.113883.3.150"/></approval></subjectOf>
      </manufacturedProduct></subject>
    </section></component>
    <component><section>
      <code code="34067-9" displayName="INDICATIONS &amp; USAGE SECTION"/>
      <title>1 INDICATIONS AND USAGE</title>
      <text><paragraph>GARDASIL is a vaccine indicated in girls and women 9 through 26 years of age.</paragraph></text>
    </section></component>
  </structuredBody></component>
</document>"#
}

fn listing(rows: Value) -> String {
    let count = rows.as_array().map_or(0, Vec::len);
    json!({"data": rows, "metadata": {"total_elements": count, "current_page": 1}}).to_string()
}

fn packaging(set: &str, brand: &str, code: &str) -> String {
    json!({"data": {"setid": set, "products": [{"product_name": brand, "product_code": code}]}})
        .to_string()
}

fn dailymed_xml_or_packaging(line: &str) -> Option<String> {
    if line.contains(&format!("/spls/{ABRYSVO_SET}.xml")) {
        return Some(abrysvo_xml().to_owned());
    }
    if line.contains(&format!("/spls/{SHINGRIX_SET}.xml")) {
        return Some(shingrix_xml().to_owned());
    }
    if line.contains(&format!("/spls/{AREXVY_SET}.xml")) {
        return Some(arexvy_kit_xml().to_owned());
    }
    if line.contains(&format!("/spls/{GARDASIL_SET}.xml")) {
        return Some(gardasil_xml().to_owned());
    }
    if line.contains(&format!("/{ABRYSVO_SET}/packaging.json")) {
        return Some(packaging(ABRYSVO_SET, "Abrysvo", "0069-0344"));
    }
    if line.contains(&format!("/{AREXVY_SET}/packaging.json")) {
        return Some(packaging(AREXVY_SET, "Arexvy", "58160-848"));
    }
    if line.contains(&format!("/{GARDASIL_SET}/packaging.json")) {
        return Some(packaging(GARDASIL_SET, "GARDASIL", "0006-4045"));
    }
    None
}

fn dailymed_body(line: &str) -> String {
    if let Some(body) = dailymed_xml_or_packaging(line) {
        return body;
    }
    if line.contains("drug_name=abrysvo") || line.contains("application_number=bla125769") {
        return listing(json!([{
            "spl_version": 15,
            "published_date": "Jul 20, 2026",
            "title": "ABRYSVO (RESPIRATORY SYNCYTIAL VIRUS VACCINE) KIT [PFIZER LABORATORIES DIV PFIZER INC]",
            "setid": ABRYSVO_SET
        }]));
    }
    if line.contains("drug_name=shingrix") || line.contains("application_number=bla125614") {
        return listing(json!([
            {
                "spl_version": 24,
                "published_date": "Sep 07, 2026",
                "title": "SHINGRIX (ZOSTER VACCINE RECOMBINANT, ADJUVANTED) KIT [GLAXOSMITHKLINE BIOLOGICALS SA]",
                "setid": SHINGRIX_SET
            },
            {
                "spl_version": 1,
                "published_date": "Mar 09, 2026",
                "title": "SHINGRIX (ZOSTER VACCINE RECOMBINANT, ADJUVANTED) INJECTION, SOLUTION [A-S MEDICATION SOLUTIONS]",
                "setid": SHINGRIX_REPACK_1
            },
            {
                "spl_version": 2,
                "published_date": "Apr 16, 2021",
                "title": "SHINGRIX (ZOSTER VACCINE RECOMBINANT, ADJUVANTED) KIT [A-S MEDICATION SOLUTIONS]",
                "setid": SHINGRIX_REPACK_2
            }
        ]));
    }
    if line.contains("drug_name=arexvy") || line.contains("application_number=bla125775") {
        return listing(json!([{
            "spl_version": 13,
            "published_date": "Aug 10, 2026",
            "title": "AREXVY (RESPIRATORY SYNCYTIAL VIRUS VACCINE RECOMBINANT, ADJUVANTED) KIT [GLAXOSMITHKLINE BIOLOGICALS SA]",
            "setid": AREXVY_SET
        }]));
    }
    if line.contains("drug_name=gardasil") {
        return listing(json!([
            {
                "spl_version": 33,
                "published_date": "Oct 23, 2026",
                "title": "GARDASIL (HUMAN PAPILLOMAVIRUS QUADRIVALENT VACCINE) INJECTION [MERCK SHARP & DOHME LLC]",
                "setid": GARDASIL_SET
            },
            {
                "spl_version": 31,
                "published_date": "Jul 22, 2026",
                "title": "GARDASIL 9 (HUMAN PAPILLOMAVIRUS 9-VALENT VACCINE) INJECTION [MERCK SHARP & DOHME LLC]",
                "setid": GARDASIL_9_SET
            }
        ]));
    }
    if line.contains(&format!("setid={ORDINARY_SET}")) {
        return listing(json!([{
            "spl_version": 7,
            "published_date": "May 01, 2026",
            "title": "ORDINARYDRUG (ORDINARY) TABLET",
            "setid": ORDINARY_SET
        }]));
    }
    listing(json!([]))
}

fn ordinary_record() -> Value {
    json!({
        "id": "33333333-3333-4333-8333-333333333334",
        "set_id": ORDINARY_SET,
        "version": "7",
        "effective_time": "20260501",
        "openfda": {
            "brand_name": ["ORDINARYDRUG"],
            "generic_name": ["ordinary"],
            "spl_set_id": [ORDINARY_SET],
            "application_number": ["NDA099999"],
            "is_original_packager": [true]
        },
        "indications_and_usage": ["Synthetic ordinary indication."]
    })
}

fn vaccine_stub(fail_dailymed: bool) -> Result<Stub, String> {
    Stub::with_headers(
        &[dailymed::OPENFDA, dailymed::HOST],
        |request| {
            if request.lines().next().unwrap_or_default().contains(".xml ") {
                "application/xml"
            } else {
                "application/json"
            }
        },
        move |request| {
            let line = request
                .lines()
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase();
            if line.contains("/dailymed/") {
                return Ok(if fail_dailymed {
                    "service unavailable".to_owned()
                } else {
                    dailymed_body(&line)
                });
            }
            if line.contains("ordinarydrug")
                || line.contains(ORDINARY_SET)
                || line.contains("nda099999")
            {
                let limit = line
                    .split("limit=")
                    .nth(1)
                    .and_then(|rest| rest.split(['&', ' ']).next())
                    .and_then(|num| num.parse::<u32>().ok())
                    .unwrap_or(1);
                return Ok(json!({
                    "meta": {"results": {"skip": 0, "limit": limit, "total": 1}},
                    "results": [ordinary_record()]
                })
                .to_string());
            }
            Ok(OPENFDA_NOT_FOUND.to_owned())
        },
        |_, bytes| bytes,
        move |request| {
            let line = request
                .lines()
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase();
            if line.contains("/dailymed/") {
                if line.contains(".xml ")
                    && !request.lines().any(|header| {
                        header.split_once(':').is_some_and(|(name, value)| {
                            name.eq_ignore_ascii_case("accept") && value.trim() == "*/*"
                        })
                    })
                {
                    return 406;
                }
                return if fail_dailymed { 503 } else { 200 };
            }
            if line.contains("ordinarydrug")
                || line.contains(ORDINARY_SET)
                || line.contains("nda099999")
            {
                200
            } else {
                404
            }
        },
        |_| String::new(),
    )
}

fn configure_typed(env: &Environment, stub: &Stub) -> Check {
    let cert = env.root().join("ca.pem");
    env.config(&json!({
        "ca_bundle": cert,
        "proxy": format!("http://{}", stub.address),
        "mcp_tool_mode": "typed"
    }))
    .map_err(|e| e.to_string())
}

fn assert_dailymed_label(
    reply: &Value,
    expected_set: &str,
    expected_version: &str,
    expected_date: &str,
    context: &str,
) -> Check {
    if reply.pointer("/status").and_then(Value::as_str) != Some("complete") {
        return Err(format!("{context}: expected complete, got {reply}"));
    }
    if reply.pointer("/result/identity/id").and_then(Value::as_str) != Some(expected_set)
        || reply
            .pointer("/result/identity/version")
            .and_then(Value::as_str)
            != Some(expected_version)
        || reply
            .pointer("/result/identity/effective_date")
            .and_then(Value::as_str)
            != Some(expected_date)
    {
        return Err(format!("{context}: identity mismatch: {reply}"));
    }
    if reply
        .pointer("/result/label/source")
        .and_then(Value::as_str)
        != Some("dailymed")
        || reply
            .pointer("/result/label/data/label/attribution/source")
            .and_then(Value::as_str)
            != Some("dailymed")
        || reply
            .pointer("/result/label/data/label/id")
            .and_then(Value::as_str)
            != Some(expected_set)
        || reply
            .pointer("/result/label/data/label/version")
            .and_then(Value::as_str)
            != Some(expected_version)
        || reply
            .pointer("/result/label/data/label/revised")
            .and_then(Value::as_str)
            != Some(expected_date)
    {
        return Err(format!(
            "{context}: DailyMed label provenance mismatch: {reply}"
        ));
    }
    let has_dailymed_source = reply
        .pointer("/sources")
        .and_then(Value::as_array)
        .is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("source") == Some(&json!("dailymed"))
                    && row.get("state") == Some(&json!("ok"))
            })
        });
    if !has_dailymed_source {
        return Err(format!("{context}: missing dailymed source row: {reply}"));
    }
    Ok(())
}

fn check_abrysvo(env: &Environment) -> Check {
    let by_name = invoke(
        env,
        vec![
            "get".into(),
            "drug".into(),
            "Abrysvo".into(),
            "label".into(),
            "--find".into(),
            "Guillain".into(),
        ],
        0,
    )?;
    assert_dailymed_label(
        &by_name,
        ABRYSVO_SET,
        "15",
        "2026-07-14",
        "Abrysvo name --find",
    )?;
    let has_warnings = by_name.pointer("/result/label/data/heading")
        == Some(&json!("warnings_and_cautions"))
        || by_name
            .pointer("/result/sections")
            .and_then(Value::as_array)
            .is_some_and(|sections| sections.contains(&json!("warnings_and_cautions")));
    if by_name.pointer("/result/label/data/search/matched") != Some(&json!(true)) || !has_warnings {
        return Err(format!(
            "Abrysvo --find did not match warnings_and_cautions: {by_name}"
        ));
    }

    let by_set = invoke(
        env,
        vec![
            "get".into(),
            "drug".into(),
            ABRYSVO_SET.into(),
            "label".into(),
            "--label-section".into(),
            "warnings_and_cautions:5.1".into(),
        ],
        0,
    )?;
    assert_dailymed_label(&by_set, ABRYSVO_SET, "15", "2026-07-14", "Abrysvo set ID")?;
    if !by_set
        .pointer("/result/label/data/text")
        .and_then(Value::as_str)
        .is_some_and(|t| t.contains("5.1 Guillain-Barré Syndrome"))
    {
        return Err(format!("Abrysvo subsection 5.1 text missing: {by_set}"));
    }
    for (number, expected) in [
        ("6.1", "6.1 Clinical Trials\n6.2 Severe\n6.2 Severe"),
        (
            "6.2",
            "6.2 Postmarketing Experience\nGuillain-Barré syndrome was assessed in a postmarketing observational study.",
        ),
    ] {
        let reply = invoke(
            env,
            vec![
                "get".into(),
                "drug".into(),
                ABRYSVO_SET.into(),
                "label".into(),
                "--label-section".into(),
                format!("adverse_reactions:{number}"),
            ],
            0,
        )?;
        if reply
            .pointer("/result/label/data/text")
            .and_then(Value::as_str)
            != Some(expected)
        {
            return Err(format!(
                "Abrysvo subsection {number} split at table row: {reply}"
            ));
        }
    }
    check_abrysvo_bla_and_sections(env)
}

fn check_abrysvo_bla_and_sections(env: &Environment) -> Check {
    let by_bla = invoke(
        env,
        vec![
            "get".into(),
            "drug".into(),
            "BLA125769".into(),
            "label".into(),
            "--find".into(),
            "Guillain".into(),
        ],
        0,
    )?;
    assert_dailymed_label(&by_bla, ABRYSVO_SET, "15", "2026-07-14", "Abrysvo BLA")?;

    let two_sections = invoke(
        env,
        vec![
            "get".into(),
            "drug".into(),
            "Abrysvo".into(),
            "label".into(),
            "--label-section".into(),
            "warnings_and_cautions,adverse_reactions".into(),
            "--section-limit".into(),
            "1".into(),
        ],
        0,
    )?;
    if two_sections.pointer("/status") != Some(&json!("complete"))
        || two_sections.pointer("/result/parts/0/reply/result/label/source")
            != Some(&json!("dailymed"))
        || two_sections.pointer("/result/parts/1/reply/result/label/source")
            != Some(&json!("dailymed"))
    {
        return Err(format!("Abrysvo two sections failed: {two_sections}"));
    }
    Ok(())
}

fn check_shingrix(env: &Environment) -> Check {
    let shingrix_name = invoke(
        env,
        vec![
            "get".into(),
            "drug".into(),
            "Shingrix".into(),
            "label".into(),
            "--find".into(),
            "Guillain".into(),
        ],
        0,
    )?;
    if shingrix_name.pointer("/status") != Some(&json!("complete"))
        || shingrix_name.pointer("/page/total") != Some(&json!(3))
        || shingrix_name
            .pointer("/next")
            .and_then(Value::as_array)
            .map(Vec::len)
            != Some(3)
    {
        return Err(format!("Shingrix name should list 3 sets: {shingrix_name}"));
    }

    let shingrix_bla = invoke(
        env,
        vec![
            "get".into(),
            "drug".into(),
            "BLA125614".into(),
            "label".into(),
            "--label-section".into(),
            "warnings_and_cautions,adverse_reactions".into(),
        ],
        0,
    )?;
    if shingrix_bla.pointer("/status") != Some(&json!("complete"))
        || shingrix_bla.pointer("/page/total") != Some(&json!(3))
    {
        return Err(format!("Shingrix BLA should list 3 sets: {shingrix_bla}"));
    }

    let shingrix_set = invoke(
        env,
        vec![
            "get".into(),
            "drug".into(),
            SHINGRIX_SET.into(),
            "label".into(),
            "--find".into(),
            "Guillain".into(),
        ],
        0,
    )?;
    assert_dailymed_label(
        &shingrix_set,
        SHINGRIX_SET,
        "24",
        "2026-08-31",
        "Shingrix set ID",
    )
}

fn check_kit_brand_and_mcp(env: &Environment) -> Check {
    let arexvy = invoke(
        env,
        vec![
            "get".into(),
            "drug".into(),
            "Arexvy".into(),
            "label".into(),
            "--label-section".into(),
            "indications_and_usage".into(),
        ],
        0,
    )?;
    assert_dailymed_label(&arexvy, AREXVY_SET, "13", "2026-07-27", "Arexvy kit")?;
    if arexvy.pointer("/result/identity/name") != Some(&json!("Arexvy"))
        || arexvy.pointer("/result/identity/route") != Some(&json!(["INTRAMUSCULAR"]))
        || arexvy.pointer("/result/identity/application_numbers") != Some(&json!(["BLA125775"]))
    {
        return Err(format!("Arexvy kit metadata mismatch: {arexvy}"));
    }

    let gardasil = invoke(
        env,
        vec![
            "get".into(),
            "drug".into(),
            "Gardasil".into(),
            "label".into(),
            "--label-section".into(),
            "indications_and_usage".into(),
        ],
        0,
    )?;
    assert_dailymed_label(
        &gardasil,
        GARDASIL_SET,
        "33",
        "2026-10-23",
        "Gardasil brand filter",
    )?;

    let mcp = exchange_with_globals(
        env,
        &[request(
            json!(1),
            "tools/call",
            json!({
                "name": "drug",
                "arguments": {
                    "action": "get",
                    "get": {"id": "Abrysvo", "section": ["label"], "find": ["Guillain"]}
                }
            }),
        )],
        &[],
    )?;
    let structured = mcp
        .first()
        .and_then(|reply| reply.pointer("/result/structuredContent"))
        .ok_or_else(|| format!("missing MCP structuredContent: {mcp:?}"))?;
    assert_dailymed_label(structured, ABRYSVO_SET, "15", "2026-07-14", "Abrysvo MCP")
}

fn abrysvo_shingrix_and_kit() -> Check {
    let (env, stub) = environment(vaccine_stub(false)?)?;
    configure_typed(&env, &stub)?;
    check_abrysvo(&env)?;
    check_shingrix(&env)?;
    check_kit_brand_and_mcp(&env)
}

fn check_ordinary_drug() -> Check {
    let (ok_env, ok_stub) = environment(vaccine_stub(false)?)?;
    let ordinary = invoke(
        &ok_env,
        vec![
            "get".into(),
            "drug".into(),
            "ORDINARYDRUG".into(),
            "label".into(),
            "--label-section".into(),
            "indications_and_usage".into(),
        ],
        0,
    )?;
    if ordinary.pointer("/status") != Some(&json!("complete"))
        || ordinary.pointer("/result/label/source") != Some(&json!("openfda-label"))
    {
        return Err(format!("ordinary drug failed: {ordinary}"));
    }
    let requests = ok_stub.finish()?;
    if requests.iter().any(|(_, req)| {
        req.contains(".xml")
            || req.contains("drug_name=")
            || req.contains("application_number=")
            || req.contains("packaging.json")
    }) {
        return Err(format!(
            "ordinary drug made unexpected DailyMed request: {requests:?}"
        ));
    }
    Ok(())
}

fn failing_and_ordinary() -> Check {
    let (fail_env, _fail_stub) = environment(vaccine_stub(true)?)?;
    for (label, args) in [
        (
            "Abrysvo name failing",
            vec![
                "get".into(),
                "drug".into(),
                "Abrysvo".into(),
                "label".into(),
                "--find".into(),
                "Guillain".into(),
            ],
        ),
        (
            "Abrysvo set ID failing",
            vec![
                "get".into(),
                "drug".into(),
                ABRYSVO_SET.into(),
                "label".into(),
                "--find".into(),
                "Guillain".into(),
            ],
        ),
        (
            "Abrysvo BLA failing",
            vec![
                "get".into(),
                "drug".into(),
                "BLA125769".into(),
                "label".into(),
                "--find".into(),
                "Guillain".into(),
            ],
        ),
    ] {
        let reply = invoke(&fail_env, args, 4)?;
        if reply.pointer("/status").and_then(Value::as_str) != Some("failed") {
            return Err(format!(
                "{label}: expected failed (not partial), got {reply}"
            ));
        }
        let text = reply.to_string();
        if !text.contains("openFDA does not carry")
            || !text.contains("https://dailymed.nlm.nih.gov/")
        {
            return Err(format!(
                "{label}: missing explanation or DailyMed link: {reply}"
            ));
        }
    }
    check_ordinary_drug()
}

fn hosted_mode() -> Check {
    let stub = vaccine_stub(false)?;
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let cert = temp.path().join("ca.pem");
    std::fs::write(&cert, &stub.certificate).map_err(|e| e.to_string())?;
    let server = Server::configured_globals(
        "127.0.0.1:0",
        Some(json!({
            "ca_bundle": cert,
            "proxy": format!("http://{}", stub.address),
            "mcp_tool_mode": "typed"
        })),
        None,
        None,
        None,
        &["--hosted".into()],
    )?;
    let abrysvo_call = request(
        json!(1),
        "tools/call",
        json!({
            "name": "drug",
            "arguments": {
                "action": "get",
                "get": {"id": "Abrysvo", "section": ["label"], "find": ["Guillain"]}
            }
        }),
    );
    let (_, abrysvo_reply) = server.request("POST", "/mcp", &abrysvo_call.to_string())?;
    let abrysvo_content = abrysvo_reply
        .pointer("/result/structuredContent")
        .ok_or_else(|| format!("hosted Abrysvo missing structuredContent: {abrysvo_reply}"))?;
    assert_dailymed_label(
        abrysvo_content,
        ABRYSVO_SET,
        "15",
        "2026-07-14",
        "hosted Abrysvo",
    )?;

    let shingrix_call = request(
        json!(2),
        "tools/call",
        json!({
            "name": "drug",
            "arguments": {
                "action": "get",
                "get": {"id": "Shingrix", "section": ["label"], "find": ["Guillain"]}
            }
        }),
    );
    let (_, shingrix_reply) = server.request("POST", "/mcp", &shingrix_call.to_string())?;
    let shingrix_content = shingrix_reply
        .pointer("/result/structuredContent")
        .ok_or_else(|| format!("hosted Shingrix missing structuredContent: {shingrix_reply}"))?;
    if shingrix_content.pointer("/status") != Some(&json!("complete"))
        || shingrix_content.pointer("/page/total") != Some(&json!(3))
    {
        return Err(format!(
            "hosted Shingrix did not list 3 sets: {shingrix_content}"
        ));
    }
    Ok(())
}

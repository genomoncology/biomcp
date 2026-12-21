//! Feature disease-orphadata: licence, NJDBOR v1.15 parsing, and schema-drift refusal.
use super::{configuration::cached, launch::Environment};
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::path::Path;

const SYNTHETIC: &str = "disease/orphadata-synthetic";
const ORPHANET_ID: &str = "disease/orphanet-id";

pub(super) const NJDBOR_PRODUCT1_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<NJDBOR date="2026-12-14 10:53:03" version="1.15 [2026-12-13]" copyright="Orphanet (c) 2026" dbserver="synthetic">
  <Availability>
    <Licence>
      <FullName lang="en">Creative Commons Attribution 4.0 International</FullName>
      <ShortIdentifier>CC-BY-4.0</ShortIdentifier>
      <LegalCode>https://creativecommons.org/licenses/by/4.0/legalcode</LegalCode>
    </Licence>
  </Availability>
  <DisorderList count="3">
    <Disorder id=":400558" class="Disorder">
      <Name lang="en">Marfan syndrome</Name>
      <DisorderType id=":358" class="DisorderType">
        <Name lang="en">Disease</Name>
        <OrphaNumber>377788</OrphaNumber>
      </DisorderType>
      <DisorderExternalReferenceSourceAssociationList count="4">
        <DisorderExternalReferenceSourceAssociation id=":1001" class="DisorderExternalReferenceSourceAssociation">
          <DisorderMappingProximityRelationship id=":310" class="DisorderMappingProximityRelationship">
            <Name lang="en">BTNT (ORPHAcode is broader than the targeted code used to represent it)</Name>
            <OrphaNumber>377809</OrphaNumber>
          </DisorderMappingProximityRelationship>
          <Reference>154700</Reference>
          <ExternalReferenceSource id=":366579" class="ExternalReferenceSource">
            <Source>OMIM</Source>
          </ExternalReferenceSource>
        </DisorderExternalReferenceSourceAssociation>
        <DisorderExternalReferenceSourceAssociation id=":1002" class="DisorderExternalReferenceSourceAssociation">
          <DisorderMappingProximityRelationship id=":311" class="DisorderMappingProximityRelationship">
            <Name lang="en">NTBT (ORPHAcode is narrower than the targeted code used to represent it)</Name>
            <OrphaNumber>377808</OrphaNumber>
          </DisorderMappingProximityRelationship>
          <Reference>610168</Reference>
          <ExternalReferenceSource id=":366579" class="ExternalReferenceSource">
            <Source>OMIM</Source>
          </ExternalReferenceSource>
        </DisorderExternalReferenceSourceAssociation>
        <DisorderExternalReferenceSourceAssociation id=":1003" class="DisorderExternalReferenceSourceAssociation">
          <DisorderMappingProximityRelationship id=":303" class="DisorderMappingProximityRelationship">
            <Name lang="en">E (Exact mapping: the two concepts are equivalent)</Name>
            <OrphaNumber>377807</OrphaNumber>
          </DisorderMappingProximityRelationship>
          <Reference>Q87.4</Reference>
          <ExternalReferenceSource id=":366583" class="ExternalReferenceSource">
            <Source>ICD-10</Source>
          </ExternalReferenceSource>
        </DisorderExternalReferenceSourceAssociation>
        <DisorderExternalReferenceSourceAssociation id=":1004" class="DisorderExternalReferenceSourceAssociation">
          <DisorderMappingProximityRelationship id=":303" class="DisorderMappingProximityRelationship">
            <Name lang="en">E (Exact mapping: the two concepts are equivalent)</Name>
            <OrphaNumber>377807</OrphaNumber>
          </DisorderMappingProximityRelationship>
          <Reference>D008382</Reference>
          <ExternalReferenceSource id=":366585" class="ExternalReferenceSource">
            <Source>MeSH</Source>
          </ExternalReferenceSource>
        </DisorderExternalReferenceSourceAssociation>
      </DisorderExternalReferenceSourceAssociationList>
      <OrphaCode>558</OrphaCode>
    </Disorder>
    <Disorder id=":400071" class="Disorder">
      <Name lang="en">Alexander disease</Name>
      <DisorderType id=":358" class="DisorderType">
        <Name lang="en">Disease</Name>
      </DisorderType>
      <DisorderExternalReferenceSourceAssociationList count="1">
        <DisorderExternalReferenceSourceAssociation id=":1005" class="DisorderExternalReferenceSourceAssociation">
          <DisorderMappingProximityRelationship id=":303" class="DisorderMappingProximityRelationship">
            <Name lang="en">E (Exact mapping: the two concepts are equivalent)</Name>
          </DisorderMappingProximityRelationship>
          <Reference>203450</Reference>
          <ExternalReferenceSource id=":366579" class="ExternalReferenceSource">
            <Source>OMIM</Source>
          </ExternalReferenceSource>
        </DisorderExternalReferenceSourceAssociation>
      </DisorderExternalReferenceSourceAssociationList>
      <OrphaCode>58</OrphaCode>
    </Disorder>
    <Disorder id=":400999" class="Disorder">
      <Name lang="en">Disorder without mappings</Name>
      <DisorderType id=":360" class="DisorderType">
        <Name lang="en">Clinical subtype</Name>
      </DisorderType>
      <DisorderExternalReferenceSourceAssociationList count="0">
      </DisorderExternalReferenceSourceAssociationList>
      <OrphaCode>999001</OrphaCode>
    </Disorder>
  </DisorderList>
</NJDBOR>
"#;

const NJDBOR_PREV_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<NJDBOR date="2026-12-14 08:15:36" version="1.14 [2026-11-03]" copyright="Orphanet (c) 2026" dbserver="synthetic">
  <Availability>
    <Licence>
      <FullName lang="en">Creative Commons Attribution 4.0 International</FullName>
      <ShortIdentifier>CC-BY-4.0</ShortIdentifier>
      <LegalCode>https://creativecommons.org/licenses/by/4.0/legalcode</LegalCode>
    </Licence>
  </Availability>
  <DisorderList count="1">
    <Disorder id=":400071" class="Disorder">
      <Name lang="en">Alexander disease</Name>
      <DisorderType id=":358" class="DisorderType">
        <Name lang="en">Disease</Name>
      </DisorderType>
      <DisorderPrevalenceAssociationList count="4">
        <DisorderPrevalenceAssociation id=":400093" class="DisorderPrevalenceAssociation">
          <Prevalence id=":366631" class="Prevalence">
            <Country id=":1115" class="GeoCountry">
              <Name lang="en">JAPAN</Name>
            </Country>
            <PrevalenceType id=":575" class="PrevalenceType">
              <Name lang="en">Annual incidence</Name>
            </PrevalenceType>
            <AverageValue>0.037</AverageValue>
            <CaseNumber/>
            <FamilyNumber/>
            <OrphanetCalculation/>
            <ExpertValidation>true</ExpertValidation>
            <PrevalenceExternalReferenceSourceAssociationList count="1">
              <PrevalenceExternalReferenceSourceAssociation id=":366632" class="PrevalenceExternalReferenceSourceAssociation">
                <Reference>21533827</Reference>
                <ExternalReferenceSource id=":366592" class="ExternalReferenceSource">
                  <Source>PMID</Source>
                </ExternalReferenceSource>
              </PrevalenceExternalReferenceSourceAssociation>
            </PrevalenceExternalReferenceSourceAssociationList>
            <PrevalenceClass id=":439" class="PrevalenceClass">
              <Name lang="en">&lt;1 / 1 000 000</Name>
            </PrevalenceClass>
          </Prevalence>
        </DisorderPrevalenceAssociation>
        <DisorderPrevalenceAssociation id=":400094" class="DisorderPrevalenceAssociation">
          <Prevalence id=":366633" class="Prevalence">
            <PrevalenceType id=":571" class="PrevalenceType">
              <Name lang="en">Point prevalence</Name>
            </PrevalenceType>
            <AverageValue/>
            <CaseNumber/>
            <FamilyNumber/>
            <OrphanetCalculation>true</OrphanetCalculation>
            <ExpertValidation/>
            <PrevalenceContinent id=":366566" class="PrevalenceContinent">
              <Name lang="en">Worldwide</Name>
            </PrevalenceContinent>
            <PrevalenceExternalReferenceSourceAssociationList count="0">
            </PrevalenceExternalReferenceSourceAssociationList>
            <PrevalenceClass id=":453" class="PrevalenceClass">
              <Name lang="en">Unknown</Name>
            </PrevalenceClass>
          </Prevalence>
        </DisorderPrevalenceAssociation>
        <DisorderPrevalenceAssociation id=":400095" class="DisorderPrevalenceAssociation">
          <Prevalence id=":367854" class="Prevalence">
            <PrevalenceType id=":567" class="PrevalenceType">
              <Name lang="en">Family(ies)</Name>
            </PrevalenceType>
            <AverageValue/>
            <CaseNumber/>
            <FamilyNumber>3</FamilyNumber>
            <OrphanetCalculation/>
            <ExpertValidation/>
            <PrevalenceContinent id=":366566" class="PrevalenceContinent">
              <Name lang="en">Worldwide</Name>
            </PrevalenceContinent>
            <PrevalenceExternalReferenceSourceAssociationList count="2">
              <PrevalenceExternalReferenceSourceAssociation id=":367856" class="PrevalenceExternalReferenceSourceAssociation">
                <Reference>19938076</Reference>
                <ExternalReferenceSource id=":366592" class="ExternalReferenceSource">
                  <Source>PMID</Source>
                </ExternalReferenceSource>
              </PrevalenceExternalReferenceSourceAssociation>
              <PrevalenceExternalReferenceSourceAssociation id=":367855" class="PrevalenceExternalReferenceSourceAssociation">
                <Reference>9158138</Reference>
                <ExternalReferenceSource id=":366592" class="ExternalReferenceSource">
                  <Source>PMID</Source>
                </ExternalReferenceSource>
              </PrevalenceExternalReferenceSourceAssociation>
            </PrevalenceExternalReferenceSourceAssociationList>
          </Prevalence>
        </DisorderPrevalenceAssociation>
        <DisorderPrevalenceAssociation id=":400096" class="DisorderPrevalenceAssociation">
          <Prevalence id=":399851" class="Prevalence">
            <PrevalenceType id=":565" class="PrevalenceType">
              <Name lang="en">Case(s)</Name>
            </PrevalenceType>
            <AverageValue/>
            <CaseNumber>6</CaseNumber>
            <FamilyNumber/>
            <OrphanetCalculation>true</OrphanetCalculation>
            <ExpertValidation/>
            <PrevalenceExternalReferenceSourceAssociationList count="1">
              <PrevalenceExternalReferenceSourceAssociation id=":399852" class="PrevalenceExternalReferenceSourceAssociation">
                <Reference>European Medicines Agency 2005</Reference>
                <ExternalReferenceSource id=":366594" class="ExternalReferenceSource">
                  <Source>Other</Source>
                </ExternalReferenceSource>
              </PrevalenceExternalReferenceSourceAssociation>
            </PrevalenceExternalReferenceSourceAssociationList>
          </Prevalence>
        </DisorderPrevalenceAssociation>
      </DisorderPrevalenceAssociationList>
      <OrphaCode>58</OrphaCode>
    </Disorder>
  </DisorderList>
</NJDBOR>
"#;

const NJDBOR_AGES_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<NJDBOR date="2026-12-14 08:14:34" version="1.14 [2026-11-03]" copyright="Orphanet (c) 2026" dbserver="synthetic">
  <Availability>
    <Licence>
      <FullName lang="en">Creative Commons Attribution 4.0 International</FullName>
      <ShortIdentifier>CC-BY-4.0</ShortIdentifier>
      <LegalCode>https://creativecommons.org/licenses/by/4.0/legalcode</LegalCode>
    </Licence>
  </Availability>
  <DisorderList count="1">
    <Disorder id=":400071" class="Disorder">
      <Name lang="en">Alexander disease</Name>
      <DisorderAverageAgeOfOnsetAssociationList count="2">
        <DisorderAverageAgeOfOnsetAssociation id=":1831077" class="DisorderAverageAgeOfOnsetAssociation">
          <AverageAgeOfOnset id=":236" class="AverageAgeOfOnset">
            <Name lang="en">Neonatal</Name>
          </AverageAgeOfOnset>
        </DisorderAverageAgeOfOnsetAssociation>
        <DisorderAverageAgeOfOnsetAssociation id=":1831078" class="DisorderAverageAgeOfOnsetAssociation">
          <AverageAgeOfOnset id=":234" class="AverageAgeOfOnset">
            <Name lang="en">Childhood</Name>
          </AverageAgeOfOnset>
        </DisorderAverageAgeOfOnsetAssociation>
      </DisorderAverageAgeOfOnsetAssociationList>
      <DisorderType id=":358" class="DisorderType">
        <Name lang="en">Disease</Name>
      </DisorderType>
      <DisorderTypeOfInheritanceAssociationList count="1">
        <DisorderTypeOfInheritanceAssociation id=":1856058" class="DisorderTypeOfInheritanceAssociation">
          <TypeOfInheritance id=":285" class="TypeOfInheritance">
            <Name lang="en">Autosomal dominant</Name>
          </TypeOfInheritance>
        </DisorderTypeOfInheritanceAssociation>
      </DisorderTypeOfInheritanceAssociationList>
      <OrphaCode>58</OrphaCode>
    </Disorder>
  </DisorderList>
</NJDBOR>
"#;

const DRIFT_RENAMED_ITEM_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<NJDBOR date="2026-12-14 10:53:03" version="1.16">
  <Availability><Licence><ShortIdentifier>CC-BY-4.0</ShortIdentifier></Licence></Availability>
  <DisorderList count="1">
    <Disorder id=":1">
      <OrphaCode>558</OrphaCode>
      <Name lang="en">Marfan syndrome</Name>
      <DisorderExternalReferenceSourceAssociationList count="1">
        <RenamedAssociation><Reference>154700</Reference></RenamedAssociation>
      </DisorderExternalReferenceSourceAssociationList>
    </Disorder>
  </DisorderList>
</NJDBOR>"#;

const DRIFT_RENAMED_SOURCE_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<NJDBOR date="2026-12-14 10:53:03" version="1.16">
  <Availability><Licence><ShortIdentifier>CC-BY-4.0</ShortIdentifier></Licence></Availability>
  <DisorderList count="1">
    <Disorder id=":1">
      <OrphaCode>558</OrphaCode>
      <Name lang="en">Marfan syndrome</Name>
      <DisorderExternalReferenceSourceAssociationList count="1">
        <DisorderExternalReferenceSourceAssociation id=":1001">
          <Reference>154700</Reference>
          <RenamedSourceContainer><Source>OMIM</Source></RenamedSourceContainer>
        </DisorderExternalReferenceSourceAssociation>
      </DisorderExternalReferenceSourceAssociationList>
    </Disorder>
  </DisorderList>
</NJDBOR>"#;

pub(super) fn trials() -> Vec<Trial> {
    let mut trials = vec![
        super::transcript::trial("disease-orphadata/other-licence-keeps-set", || {
            other_licence().map_err(Into::into)
        }),
        super::transcript::trial("disease-orphadata/njdbor-v1-15-xrefs", || {
            njdbor_xrefs().map_err(Into::into)
        }),
        super::transcript::trial("disease-orphadata/njdbor-v1-15-epidemiology", || {
            njdbor_epidemiology().map_err(Into::into)
        }),
        super::transcript::trial("disease-orphadata/schema-drift-refused", || {
            schema_drift_refused().map_err(Into::into)
        }),
    ];
    trials.extend(super::orphadata_api::trials());
    trials
}

fn other_licence() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let cache = env.root().join("orphadata-case-cache");
    let good = super::launch::fixtures().join("replies").join(SYNTHETIC);
    let first = run(&env, cached(&["sync", "orphadata"], &cache, Some(&good)))?;
    if first.pointer("/result/rows") != Some(&json!(4)) {
        return Err(format!("synthetic set did not install: {first}"));
    }
    let other = env.root().join("other-licence");
    super::response_cases::copy_capture(SYNTHETIC, &other, |_, record| {
        let prevalence = record
            .get("url")
            .and_then(Value::as_str)
            .is_some_and(|url| url.ends_with("en_product9_prev.xml"));
        if let Some(Value::String(body)) = record.pointer_mut("/exchanges/0/body/value")
            && prevalence
        {
            *body = body.replace(
                "<ShortIdentifier>CC-BY-4.0<",
                "<ShortIdentifier>CC-BY-NC-4.0<",
            );
        }
    })
    .map_err(|e| e.to_string())?;
    let refused = run(
        &env,
        cached(&["sync", "orphadata", "--fresh"], &cache, Some(&other)),
    )?;
    if refused.get("status") == Some(&json!("complete")) {
        return Err(format!("a CC-BY-NC-4.0 file was installed: {refused}"));
    }
    let kept = run(
        &env,
        cached(
            &[
                "get",
                "disease",
                "Orphanet:900001",
                "prevalence",
                "--source",
                "orphadata",
            ],
            &cache,
            Some(&other),
        ),
    )?;
    if kept.pointer("/result/items/0/prevalence/1/value") != Some(&json!("1.5")) {
        return Err(format!(
            "the installed set did not survive the refusal: {kept}"
        ));
    }
    Ok(())
}

fn njdbor_xrefs() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let cache = env.root().join("njdbor-xrefs-cache");
    let replay = env.root().join("njdbor-xrefs");
    replace_product1(&replay, NJDBOR_PRODUCT1_XML)?;
    let synced = run(
        &env,
        cached(&["sync", "orphadata", "--xrefs"], &cache, Some(&replay)),
    )?;
    if synced.get("status") != Some(&json!("complete"))
        || synced.pointer("/result/rows") != Some(&json!(3))
    {
        return Err(format!("NJDBOR product 1 sync failed: {synced}"));
    }
    let marfan = run(
        &env,
        cached(
            &[
                "get",
                "disease",
                "ORPHA:558",
                "xrefs",
                "--source",
                "orphadata",
            ],
            &cache,
            Some(&replay),
        ),
    )?;
    if marfan.get("status") != Some(&json!("complete"))
        || marfan.pointer("/page/total") != Some(&json!(2))
        || marfan.pointer("/result/items/0/object/id") != Some(&json!("OMIM:154700"))
        || marfan.pointer("/result/items/0/predicate") != Some(&json!("orphadata:BTNT"))
        || marfan.pointer("/result/items/1/object/id") != Some(&json!("OMIM:610168"))
        || marfan.pointer("/result/items/1/predicate") != Some(&json!("orphadata:NTBT"))
        || marfan.pointer("/result/items/0/attribution/release")
            != Some(&json!("2026-12-14 10:53:03"))
        || marfan.pointer("/result/items/0/attribution/version")
            != Some(&json!("1.15 [2026-12-13]"))
    {
        return Err(format!("unexpected NJDBOR Marfan xrefs reply: {marfan}"));
    }
    let alexander = run(
        &env,
        cached(
            &[
                "get",
                "disease",
                "ORPHA:58",
                "xrefs",
                "--source",
                "orphadata",
            ],
            &cache,
            Some(&replay),
        ),
    )?;
    if alexander.get("status") != Some(&json!("complete"))
        || alexander.pointer("/page/total") != Some(&json!(1))
        || alexander.pointer("/result/items/0/object/id") != Some(&json!("OMIM:203450"))
        || alexander.pointer("/result/items/0/predicate") != Some(&json!("orphadata:E"))
    {
        return Err(format!(
            "unexpected NJDBOR Alexander xrefs reply: {alexander}"
        ));
    }
    Ok(())
}

fn njdbor_epidemiology() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let cache = env.root().join("njdbor-epi-cache");
    let replay = env.root().join("njdbor-epi");
    replace_product9(&replay, NJDBOR_PREV_XML, NJDBOR_AGES_XML)?;
    let synced = run(&env, cached(&["sync", "orphadata"], &cache, Some(&replay)))?;
    if synced.get("status") != Some(&json!("complete"))
        || synced.pointer("/result/rows") != Some(&json!(2))
    {
        return Err(format!("NJDBOR product 9 sync failed: {synced}"));
    }
    let reply = run(
        &env,
        cached(
            &[
                "get",
                "disease",
                "ORPHA:58",
                "prevalence",
                "--source",
                "orphadata",
            ],
            &cache,
            Some(&replay),
        ),
    )?;
    if reply.get("status") != Some(&json!("complete"))
        || reply.pointer("/result/items/0/prevalence/0/value") != Some(&json!("0.037"))
        || reply.pointer("/result/items/0/prevalence/0/geography") != Some(&json!("JAPAN"))
        || reply.pointer("/result/items/0/prevalence/0/validation") != Some(&json!("Validated"))
        || reply.pointer("/result/items/0/prevalence/0/pmids") != Some(&json!(["21533827"]))
        || reply
            .pointer("/result/items/0/prevalence/1/value")
            .is_some()
        || reply.pointer("/result/items/0/prevalence/1/geography") != Some(&json!("Worldwide"))
        || reply.pointer("/result/items/0/prevalence/1/class") != Some(&json!("Unknown"))
        || reply.pointer("/result/items/0/prevalence/2/value") != Some(&json!("3"))
        || reply.pointer("/result/items/0/prevalence/2/kind") != Some(&json!("Family(ies)"))
        || reply.pointer("/result/items/0/prevalence/2/pmids")
            != Some(&json!(["19938076", "9158138"]))
        || reply.pointer("/result/items/0/prevalence/3/value") != Some(&json!("6"))
        || reply.pointer("/result/items/0/prevalence/3/kind") != Some(&json!("Case(s)"))
        || reply.pointer("/result/items/0/prevalence/3/source")
            != Some(&json!("European Medicines Agency 2005"))
        || reply.pointer("/result/items/0/onset") != Some(&json!(["Neonatal", "Childhood"]))
        || reply.pointer("/result/items/0/inheritance") != Some(&json!(["Autosomal dominant"]))
    {
        return Err(format!("unexpected NJDBOR epidemiology reply: {reply}"));
    }
    Ok(())
}

fn schema_drift_refused() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let cache = env.root().join("schema-drift-cache");
    schema_drift_product1_refused(&env, &cache)?;
    schema_drift_product9_refused(&env, &cache)?;
    Ok(())
}

fn schema_drift_product1_refused(env: &Environment, cache: &Path) -> Result<(), String> {
    let legacy_xrefs = super::launch::fixtures().join("replies").join(ORPHANET_ID);
    let installed = run(
        env,
        cached(
            &["sync", "orphadata", "--xrefs"],
            cache,
            Some(&legacy_xrefs),
        ),
    )?;
    if installed.get("status") != Some(&json!("complete")) {
        return Err(format!("legacy product 1 did not install: {installed}"));
    }
    let mut disorders = String::new();
    for code in 900001..=900012 {
        disorders.push_str(&format!(
            r#"<Disorder id=":{code}">
              <OrphaCode>{code}</OrphaCode>
              <Name lang="en">Synthetic disorder {code}</Name>
              <RenamedExternalReferenceList count="1">
                <RenamedExternalReference>
                  <Source>OMIM</Source>
                  <Reference>100000</Reference>
                </RenamedExternalReference>
              </RenamedExternalReferenceList>
            </Disorder>"#
        ));
    }
    let renamed_container = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<NJDBOR date="2026-12-14 10:53:03" version="1.16 [2026-12-14]">
  <Availability><Licence><ShortIdentifier>CC-BY-4.0</ShortIdentifier></Licence></Availability>
  <DisorderList count="12">{disorders}</DisorderList>
</NJDBOR>"#
    );
    for (label, xml) in [
        ("drift-product1-container", renamed_container.as_str()),
        ("drift-product1-item", DRIFT_RENAMED_ITEM_XML),
        ("drift-product1-source", DRIFT_RENAMED_SOURCE_XML),
    ] {
        let replay = env.root().join(label);
        replace_product1(&replay, xml)?;
        let refused = run(
            env,
            cached(
                &["sync", "orphadata", "--xrefs", "--fresh"],
                cache,
                Some(&replay),
            ),
        )?;
        if refused.get("status") == Some(&json!("complete"))
            || refused.pointer("/sources/0/reason") != Some(&json!("bad-reply"))
        {
            return Err(format!("{label} was not refused as bad-reply: {refused}"));
        }
    }
    let kept = run(
        env,
        cached(
            &[
                "get",
                "disease",
                "ORPHA:115",
                "xrefs",
                "--source",
                "orphadata",
            ],
            cache,
            Some(&legacy_xrefs),
        ),
    )?;
    if kept.pointer("/page/total") != Some(&json!(3)) {
        return Err(format!(
            "installed xrefs did not survive schema-drift refusal: {kept}"
        ));
    }
    Ok(())
}

fn schema_drift_product9_refused(env: &Environment, cache: &Path) -> Result<(), String> {
    let legacy_epi = super::launch::fixtures().join("replies").join(SYNTHETIC);
    let installed_epi = run(
        env,
        cached(&["sync", "orphadata"], cache, Some(&legacy_epi)),
    )?;
    if installed_epi.get("status") != Some(&json!("complete")) {
        return Err(format!("legacy product 9 did not install: {installed_epi}"));
    }
    let mut empty_disorders = String::new();
    for code in 900101..=900112 {
        empty_disorders.push_str(&format!(
            r#"<Disorder id=":{code}">
              <OrphaCode>{code}</OrphaCode>
              <Name lang="en">Synthetic disorder {code}</Name>
              <RenamedEpidemiologyList count="1"/>
            </Disorder>"#
        ));
    }
    let drift_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<NJDBOR date="2026-12-14 08:15:36" version="1.16">
  <Availability><Licence><ShortIdentifier>CC-BY-4.0</ShortIdentifier></Licence></Availability>
  <DisorderList count="12">{empty_disorders}</DisorderList>
</NJDBOR>"#
    );
    for (label, target_file) in [
        ("drift-product9-prev", "en_product9_prev.xml"),
        ("drift-product9-ages", "en_product9_ages.xml"),
    ] {
        let drift_epi = env.root().join(label);
        super::response_cases::copy_capture(SYNTHETIC, &drift_epi, |_, record| {
            let matches = record
                .get("url")
                .and_then(Value::as_str)
                .is_some_and(|url| url.ends_with(target_file));
            if matches
                && let Some(Value::String(body)) = record.pointer_mut("/exchanges/0/body/value")
            {
                *body = drift_xml.clone();
            }
        })
        .map_err(|e| e.to_string())?;
        let refused_epi = run(
            env,
            cached(&["sync", "orphadata", "--fresh"], cache, Some(&drift_epi)),
        )?;
        if refused_epi.get("status") == Some(&json!("complete"))
            || refused_epi.pointer("/sources/0/reason") != Some(&json!("bad-reply"))
        {
            return Err(format!(
                "{label} with 0 decoded epidemiology entries was not refused: {refused_epi}"
            ));
        }
    }
    Ok(())
}

fn replace_product1(dest: &Path, xml: &str) -> Result<(), String> {
    super::response_cases::copy_capture(ORPHANET_ID, dest, |_, record| {
        if let Some(Value::String(body)) = record.pointer_mut("/exchanges/0/body/value") {
            *body = xml.to_owned();
        }
    })
    .map_err(|e| e.to_string())
}

fn replace_product9(dest: &Path, prev_xml: &str, ages_xml: &str) -> Result<(), String> {
    super::response_cases::copy_capture(SYNTHETIC, dest, |_, record| {
        let is_prev = record
            .get("url")
            .and_then(Value::as_str)
            .is_some_and(|url| url.ends_with("en_product9_prev.xml"));
        let is_ages = record
            .get("url")
            .and_then(Value::as_str)
            .is_some_and(|url| url.ends_with("en_product9_ages.xml"));
        if let Some(Value::String(body)) = record.pointer_mut("/exchanges/0/body/value") {
            if is_prev {
                *body = prev_xml.to_owned();
            } else if is_ages {
                *body = ages_xml.to_owned();
            }
        }
    })
    .map_err(|e| e.to_string())
}

/// Runs one command and returns its JSON reply whatever its exit, which the caller judges.
pub(super) fn run(env: &Environment, args: Vec<String>) -> Result<Value, String> {
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), &args)
        .output()
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("{e}; stderr: {}", String::from_utf8_lossy(&output.stderr)))
}

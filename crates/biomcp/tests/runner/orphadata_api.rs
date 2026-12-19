//! Feature disease-orphadata & disease-ols: single-code Orphadata API reads without the
//! whole product 1 file, stored-file priority, and external-vocabulary disease search guidance
//! across CLI, MCP stdio, and hosted HTTP mode.
use super::{
    launch::Environment,
    mcp,
    network_stub::Stub,
    orphadata_sync::{NJDBOR_PRODUCT1_XML, run},
    transcript,
};
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::fs;

const EXACT_API_JSON: &str = r#"{
  "data": {
    "__count": 1,
    "__licence": {
      "identifier": "CC-BY-4.0",
      "link": "https://creativecommons.org/licenses/by/4.0",
      "name": "Creative Commons Attribution 4.0 International"
    },
    "results": {
      "Date": "2026-12-14 11:18:08",
      "Disorder Group": "Disorder",
      "ExternalReference": [
        {
          "DisorderMappingRelation": "E (Exact mapping: the two concepts are equivalent)",
          "DisorderMappingValidationStatus": "Validated",
          "Reference": "0011423",
          "Source": "MONDO"
        },
        {
          "DisorderMappingRelation": "E (Exact mapping: the two concepts are equivalent)",
          "DisorderMappingValidationStatus": "Validated",
          "Reference": "604286",
          "Source": "OMIM"
        },
        {
          "DisorderMappingRelation": "NTBT (ORPHAcode is narrower than the targeted code used to represent it)",
          "DisorderMappingValidationStatus": "Validated",
          "Reference": "G71.0",
          "Source": "ICD-10"
        }
      ],
      "ORPHAcode": 119,
      "Preferred term": "Synthetic beta-sarcoglycanopathy",
      "Typology": "Disease"
    }
  }
}"#;

const MULTI_OMIM_API_JSON: &str = r#"{
  "data": {
    "__count": 1,
    "__licence": {
      "identifier": "CC-BY-4.0",
      "link": "https://creativecommons.org/licenses/by/4.0",
      "name": "Creative Commons Attribution 4.0 International"
    },
    "results": {
      "Date": "2026-12-14 11:18:08",
      "Disorder Group": "Disorder",
      "ExternalReference": [
        {
          "DisorderMappingRelation": "E (Exact mapping: the two concepts are equivalent)",
          "DisorderMappingValidationStatus": "Validated",
          "Reference": "Q87.4",
          "Source": "ICD-10"
        },
        {
          "DisorderMappingRelation": "BTNT (ORPHAcode is broader than the targeted code used to represent it)",
          "DisorderMappingValidationStatus": "Validated",
          "Reference": "154700",
          "Source": "OMIM"
        },
        {
          "DisorderMappingRelation": "NTBT (ORPHAcode is narrower than the targeted code used to represent it)",
          "DisorderMappingValidationStatus": "Validated",
          "Reference": "610168",
          "Source": "OMIM"
        },
        {
          "DisorderMappingRelation": "E (Exact mapping: the two concepts are equivalent)",
          "DisorderMappingValidationStatus": "Validated",
          "Reference": "0007947",
          "Source": "MONDO"
        }
      ],
      "ORPHAcode": 558,
      "Preferred term": "Synthetic Marfan syndrome",
      "Typology": "Disease"
    }
  }
}"#;

const NOT_FOUND_API_JSON: &str = r#"{
  "error": {
    "code": 404,
    "message": "message to define",
    "type": "Query not found"
  }
}"#;

const WRONG_LICENCE_API_JSON: &str = r#"{
  "data": {
    "__count": 1,
    "__licence": {
      "identifier": "CC-BY-NC-4.0",
      "link": "https://creativecommons.org/licenses/by-nc/4.0",
      "name": "Creative Commons Attribution-NonCommercial 4.0 International"
    },
    "results": {
      "Date": "2026-12-14 11:18:08",
      "ExternalReference": [],
      "ORPHAcode": 500001,
      "Preferred term": "Synthetic noncommercial disorder",
      "Typology": "Disease"
    }
  }
}"#;

const OLS_EMPTY_JSON: &str = r#"{
  "response": {
    "numFound": 0,
    "start": 0,
    "docs": []
  }
}"#;

const HGNC_EMPTY_JSON: &str = r#"{
  "response": {
    "numFound": 0,
    "docs": []
  }
}"#;

const MYDISEASE_OMIM_604286_JSON: &str = r#"{
  "_id": "MONDO:0011423",
  "_version": 1,
  "mondo": {
    "mondo": "MONDO:0011423",
    "label": "Synthetic LGMD2E",
    "xrefs": {
      "omim": ["604286"],
      "orphanet": ["119"]
    }
  }
}"#;

pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript::trial("disease-orphadata/api-single-code-xrefs", || {
            api_single_code_xrefs().map_err(Into::into)
        }),
        transcript::trial("disease-orphadata/stored-file-answers-first", || {
            stored_file_answers_first().map_err(Into::into)
        }),
        transcript::trial("disease-ols/search-external-id-points-to-get", || {
            search_external_id_points_to_get().map_err(Into::into)
        }),
    ]
}

fn configure_stub(env: &Environment, stub: &Stub, extra: Value) -> Result<(), String> {
    stub.retain(env.shared_root());
    let ca = env.root().join("orphadata-api-ca.pem");
    fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    let mut config = json!({
        "proxy": format!("http://{}", stub.address),
        "ca_bundle": ca,
    });
    if let (Some(config), Some(extra)) = (config.as_object_mut(), extra.as_object()) {
        config.extend(extra.clone());
    }
    env.config(&config).map_err(|e| e.to_string())
}

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|word| (*word).to_owned()).collect()
}

fn cli_with_exit(env: &Environment, args: &[String], expected_exit: i32) -> Result<Value, String> {
    let output = env
        .command(env!("CARGO_BIN_EXE_biomcp"), args)
        .output()
        .map_err(|e| e.to_string())?;
    let reply: Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("{e}; stderr: {}", String::from_utf8_lossy(&output.stderr)))?;
    if output.status.code() != Some(expected_exit) {
        return Err(format!(
            "{args:?}: expected exit {expected_exit}, got {:?}: {reply}",
            output.status.code()
        ));
    }
    Ok(reply)
}

#[derive(Clone, Copy)]
enum Surface {
    Cli,
    Mcp,
    Hosted,
}

impl Surface {
    const ALL: [Self; 3] = [Self::Cli, Self::Mcp, Self::Hosted];

    fn name(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Mcp => "mcp",
            Self::Hosted => "hosted",
        }
    }

    fn call(self, env: &Environment, args: &[String], expected_exit: i32) -> Result<Value, String> {
        let is_error = expected_exit >= 2;
        match self {
            Self::Cli => cli_with_exit(env, args, expected_exit),
            Self::Mcp => mcp::call_with_globals(env, args, is_error, &[]),
            Self::Hosted => mcp::call_text_hosted(env, args, is_error, &[]).map(|(v, _)| v),
        }
    }
}

fn api_stub() -> Result<Stub, String> {
    Stub::with_headers(
        &["api.orphadata.com", "www.orphadata.com"],
        |_| "application/json",
        |request| {
            if request.contains("/data/xml/en_product1.xml") {
                return Err(format!(
                    "whole product 1 file should not be fetched: {request}"
                ));
            }
            if request.contains("/rd-cross-referencing/orphacodes/119") {
                Ok(EXACT_API_JSON.to_owned())
            } else if request.contains("/rd-cross-referencing/orphacodes/558") {
                Ok(MULTI_OMIM_API_JSON.to_owned())
            } else if request.contains("/rd-cross-referencing/orphacodes/999999") {
                Ok(NOT_FOUND_API_JSON.to_owned())
            } else if request.contains("/rd-cross-referencing/orphacodes/500000") {
                Ok(r#"{"error":{"code":500,"type":"Internal Server Error"}}"#.to_owned())
            } else if request.contains("/rd-cross-referencing/orphacodes/500001") {
                Ok(WRONG_LICENCE_API_JSON.to_owned())
            } else {
                Err(format!("unexpected Orphadata request: {request}"))
            }
        },
        |_, bytes| bytes,
        |request| {
            if request.contains("/rd-cross-referencing/orphacodes/999999") {
                404
            } else if request.contains("/rd-cross-referencing/orphacodes/500000") {
                500
            } else {
                200
            }
        },
        |_| String::new(),
    )
}

fn api_single_code_xrefs() -> Result<(), String> {
    for surface in Surface::ALL {
        let env = Environment::new().map_err(|e| e.to_string())?;
        let stub = api_stub()?;
        configure_stub(&env, &stub, json!({"auto_sync_max_bytes": 1000}))?;

        check_exact_mapping(surface, &env)?;
        check_multi_omim(surface, &env)?;
        check_api_errors(surface, &env)?;

        let requests = stub.finish()?;
        if requests.iter().any(|(connect, req)| {
            connect.contains("www.orphadata.com") || req.contains("en_product1.xml")
        }) {
            return Err(format!(
                "{} unexpectedly requested product 1 file: {requests:?}",
                surface.name()
            ));
        }
    }
    Ok(())
}

fn check_exact_mapping(surface: Surface, env: &Environment) -> Result<(), String> {
    let exact = surface.call(
        env,
        &words(&[
            "get",
            "disease",
            "ORPHA:119",
            "xrefs",
            "--source",
            "orphadata",
        ]),
        0,
    )?;
    let notices = exact
        .pointer("/sources/0/notices")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let has_date = notices
        .iter()
        .any(|n| n.get("data_date") == Some(&json!("2026-12-14 11:18:08")));
    let has_legal = notices.iter().any(|n| {
        n.get("message")
            .and_then(Value::as_str)
            .is_some_and(|m| m.contains("Orphanet/Orphadata data"))
    });
    if exact.get("status") != Some(&json!("complete"))
        || exact.pointer("/page/total") != Some(&json!(1))
        || exact.pointer("/result/items/0/subject/id") != Some(&json!("ORPHA:119"))
        || exact.pointer("/result/items/0/subject/label")
            != Some(&json!("Synthetic beta-sarcoglycanopathy"))
        || exact.pointer("/result/items/0/object/id") != Some(&json!("OMIM:604286"))
        || exact.pointer("/result/items/0/predicate") != Some(&json!("orphadata:E"))
        || exact.pointer("/result/items/0/description")
            != Some(&json!("E (Exact mapping: the two concepts are equivalent)"))
        || exact.pointer("/result/items/0/attribution/source") != Some(&json!("orphadata"))
        || exact.pointer("/result/items/0/attribution/release")
            != Some(&json!("2026-12-14 11:18:08"))
        || exact.pointer("/result/items/0/attribution/url")
            != Some(&json!(
                "https://api.orphadata.com/rd-cross-referencing/orphacodes/119"
            ))
        || !has_date
        || !has_legal
    {
        return Err(format!(
            "{} exact mapping mismatch: {exact}",
            surface.name()
        ));
    }
    Ok(())
}

fn check_multi_omim(surface: Surface, env: &Environment) -> Result<(), String> {
    let multi = surface.call(
        env,
        &words(&[
            "get",
            "disease",
            "ORPHA:558",
            "xrefs",
            "--source",
            "orphadata",
        ]),
        0,
    )?;
    if multi.get("status") != Some(&json!("complete"))
        || multi.pointer("/page/total") != Some(&json!(2))
        || multi.pointer("/result/items/0/object/id") != Some(&json!("OMIM:154700"))
        || multi.pointer("/result/items/0/predicate") != Some(&json!("orphadata:BTNT"))
        || multi.pointer("/result/items/1/object/id") != Some(&json!("OMIM:610168"))
        || multi.pointer("/result/items/1/predicate") != Some(&json!("orphadata:NTBT"))
        || multi.pointer("/result/items/0/attribution/release")
            != Some(&json!("2026-12-14 11:18:08"))
    {
        return Err(format!(
            "{} multi-OMIM mapping mismatch: {multi}",
            surface.name()
        ));
    }
    Ok(())
}

fn check_api_errors(surface: Surface, env: &Environment) -> Result<(), String> {
    let unknown = surface.call(
        env,
        &words(&[
            "get",
            "disease",
            "ORPHA:999999",
            "xrefs",
            "--source",
            "orphadata",
        ]),
        1,
    )?;
    if unknown.get("status") != Some(&json!("absent"))
        || unknown.pointer("/page/total") != Some(&json!(0))
        || unknown.pointer("/sources/0/state") != Some(&json!("ok"))
    {
        return Err(format!(
            "{} unknown code mismatch: {unknown}",
            surface.name()
        ));
    }

    let failed = surface.call(
        env,
        &words(&[
            "get",
            "disease",
            "ORPHA:500000",
            "xrefs",
            "--source",
            "orphadata",
        ]),
        4,
    )?;
    if failed.get("status") != Some(&json!("failed"))
        || failed.pointer("/sources/0/state") != Some(&json!("failed"))
        || failed.pointer("/sources/0/reason") != Some(&json!("unavailable"))
    {
        return Err(format!("{} API failure mismatch: {failed}", surface.name()));
    }

    let wrong_licence = surface.call(
        env,
        &words(&[
            "get",
            "disease",
            "ORPHA:500001",
            "xrefs",
            "--source",
            "orphadata",
        ]),
        4,
    )?;
    if wrong_licence.get("status") != Some(&json!("failed"))
        || wrong_licence.pointer("/sources/0/reason") != Some(&json!("bad-reply"))
    {
        return Err(format!(
            "{} wrong API licence was not refused: {wrong_licence}",
            surface.name()
        ));
    }
    Ok(())
}

fn stored_file_answers_first() -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let stub = Stub::with_headers(
        &["www.orphadata.com", "api.orphadata.com"],
        |request| {
            if request.contains(".xml") {
                "application/xml"
            } else {
                "application/json"
            }
        },
        |request| {
            if request.contains("/data/xml/en_product1.xml") {
                Ok(NJDBOR_PRODUCT1_XML.to_owned())
            } else {
                Err(format!(
                    "stored file must answer before API; saw request: {request}"
                ))
            }
        },
        |_, bytes| bytes,
        |_| 200,
        |_| String::new(),
    )?;
    configure_stub(&env, &stub, json!({}))?;

    let synced = run(&env, words(&["sync", "orphadata", "--xrefs"]))?;
    if synced.get("status") != Some(&json!("complete"))
        || synced.pointer("/result/rows") != Some(&json!(3))
    {
        return Err(format!("sync orphadata --xrefs failed: {synced}"));
    }

    let query = words(&[
        "get",
        "disease",
        "ORPHA:558",
        "xrefs",
        "--source",
        "orphadata",
    ]);
    for surface in Surface::ALL {
        let reply = surface.call(&env, &query, 0)?;
        if reply.get("status") != Some(&json!("complete"))
            || reply.pointer("/page/total") != Some(&json!(2))
            || reply.pointer("/result/items/0/object/id") != Some(&json!("OMIM:154700"))
            || reply.pointer("/result/items/0/predicate") != Some(&json!("orphadata:BTNT"))
            || reply.pointer("/result/items/0/attribution/version")
                != Some(&json!("1.15 [2026-12-13]"))
            || reply.pointer("/result/items/0/attribution/url")
                != Some(&json!("https://www.orphadata.com/data/xml/en_product1.xml"))
        {
            return Err(format!(
                "{} stored file did not answer with file attribution: {reply}",
                surface.name()
            ));
        }
    }

    let requests = stub.finish()?;
    if requests.len() != 1
        || requests
            .first()
            .is_none_or(|(connect, _)| !connect.contains("www.orphadata.com"))
    {
        return Err(format!(
            "expected only the initial sync request to www.orphadata.com, saw {requests:?}"
        ));
    }
    Ok(())
}

fn search_external_id_points_to_get() -> Result<(), String> {
    let stub = Stub::with_headers(
        &["www.ebi.ac.uk", "mydisease.info", "rest.genenames.org"],
        |_| "application/json",
        |request| {
            if request.contains("/ols4/api/search") {
                Ok(OLS_EMPTY_JSON.to_owned())
            } else if request.contains("/fetch/omim_id/604286") {
                Ok(HGNC_EMPTY_JSON.to_owned())
            } else if request.contains("/v1/disease/OMIM%3A604286")
                || request.contains("/v1/disease/OMIM:604286")
            {
                Ok(MYDISEASE_OMIM_604286_JSON.to_owned())
            } else {
                Err(format!("unexpected request: {request}"))
            }
        },
        |_, bytes| bytes,
        |_| 200,
        |_| String::new(),
    )?;
    let env = Environment::new().map_err(|e| e.to_string())?;
    configure_stub(&env, &stub, json!({}))?;

    for surface in Surface::ALL {
        check_external_search_surface(surface, &env)?;
    }
    let _ = stub.finish()?;
    Ok(())
}

fn check_external_search_surface(surface: Surface, env: &Environment) -> Result<(), String> {
    let search = surface.call(env, &words(&["search", "disease", "OMIM:604286"]), 0)?;
    let next_args: Vec<String> = search
        .pointer("/next/0/args")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            format!(
                "{} missing next step for OMIM:604286: {search}",
                surface.name()
            )
        })?
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let notice = search
        .pointer("/sources/0/notices/0/message")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if search.get("status") != Some(&json!("complete"))
        || search.pointer("/page/total") != Some(&json!(0))
        || search.pointer("/next/0/kind") != Some(&json!("disambiguate"))
        || !next_args.starts_with(&["get".into(), "disease".into(), "OMIM:604286".into()])
        || !notice.contains("OMIM:604286")
    {
        return Err(format!(
            "{} search disease OMIM:604286 mismatch: {search}",
            surface.name()
        ));
    }

    let got = surface.call(env, &next_args, 0)?;
    if got.get("status") != Some(&json!("complete"))
        || got.pointer("/result/returned_id") != Some(&json!("MONDO:0011423"))
    {
        return Err(format!(
            "{} following next step {next_args:?} failed: {got}",
            surface.name()
        ));
    }

    let orpha = surface.call(env, &words(&["search", "disease", "ORPHA:119"]), 0)?;
    let orpha_args: Vec<String> = orpha
        .pointer("/next/0/args")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            format!(
                "{} missing next step for ORPHA:119: {orpha}",
                surface.name()
            )
        })?
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    if orpha.pointer("/next/0/kind") != Some(&json!("disambiguate"))
        || !orpha_args.starts_with(&["get".into(), "disease".into(), "ORPHA:119".into()])
    {
        return Err(format!(
            "{} search disease ORPHA:119 mismatch: {orpha}",
            surface.name()
        ));
    }

    let mesh = surface.call(env, &words(&["search", "disease", "MESH:D009369"]), 0)?;
    let has_next = mesh
        .get("next")
        .and_then(Value::as_array)
        .is_some_and(|steps| !steps.is_empty());
    if has_next {
        return Err(format!(
            "{} MESH search unexpectedly offered next step: {mesh}",
            surface.name()
        ));
    }
    Ok(())
}

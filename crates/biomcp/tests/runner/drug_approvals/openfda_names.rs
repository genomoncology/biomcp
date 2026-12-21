//! Drugs@FDA name matching on openFDA's own brand/generic fields when `products` is empty
//! or has no match, preferring product matches when both exist, and offering a label's
//! application number in `next` when Drugs@FDA still finds nothing (1601).
use crate::runner::{launch::Environment, network_stub::Stub, trial_get::command};
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::fs;

type Check = Result<(), String>;

const NOT_FOUND: &str = r#"{"error":{"code":"NOT_FOUND","message":"No matches found!"}}"#;
const DATASET_DATE: &str = "2026-12-18";

pub(super) fn trials() -> Vec<Trial> {
    vec![
        super::super::transcript_trial("drug-approvals/openfda-names-no-products", || {
            no_products().map_err(Into::into)
        }),
        super::super::transcript_trial("drug-approvals/openfda-names-product-preferred", || {
            product_preferred().map_err(Into::into)
        }),
        super::super::transcript_trial("drug-approvals/openfda-names-generic-unchanged", || {
            generic_unchanged().map_err(Into::into)
        }),
        super::super::transcript_trial("drug-approvals/openfda-names-markets", || {
            markets_no_products().map_err(Into::into)
        }),
        super::super::transcript_trial(
            "drug-approvals/openfda-names-label-application-next",
            || label_application_next().map_err(Into::into),
        ),
    ]
}

fn env_for(stub: &Stub) -> Result<Environment, String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    stub.retain(env.shared_root());
    let ca = env.root().join("ca.pem");
    fs::write(&ca, &stub.certificate).map_err(|e| e.to_string())?;
    env.config(&json!({
        "proxy": format!("http://{}", stub.address),
        "ca_bundle": ca,
        "source_data_max_age_days": 1_000_000
    }))
    .map_err(|e| e.to_string())?;
    Ok(env)
}

fn run(env: &Environment, args: &[&str], exit: i32) -> Result<Value, String> {
    let words: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    command(env, &words, &[], exit)
}

fn request_line(request: &str) -> &str {
    request.lines().next().unwrap_or_default()
}

fn param(line: &str, name: &str) -> Option<String> {
    let query = line.split_whitespace().nth(1)?.split_once('?')?.1;
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == name).then(|| v.to_owned())
    })
}

fn query_u32(line: &str, name: &str, default: u32) -> u32 {
    param(line, name)
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn page_json(line: &str, rows: &[Value], total: usize) -> String {
    let skip = query_u32(line, "skip", 0);
    let limit = query_u32(line, "limit", 10);
    let slice: Vec<&Value> = rows
        .iter()
        .skip(skip as usize)
        .take(limit as usize)
        .collect();
    json!({
        "meta": {
            "last_updated": DATASET_DATE,
            "results": {
                "skip": skip,
                "limit": limit,
                "total": total,
            }
        },
        "results": slice
    })
    .to_string()
}

fn khondaya_row() -> Value {
    json!({
        "application_number": "BLA761479",
        "sponsor_name": "NOVARTIS PHARMS CORP",
        "submissions": [
            {
                "submission_type": "ORIG",
                "submission_number": "1",
                "submission_status": "AP",
                "submission_status_date": "20261214",
                "review_priority": "PRIORITY",
                "submission_class_code": "TYPE 1",
                "submission_class_code_description": "Type 1 - New Molecular Entity"
            }
        ],
        "openfda": {
            "brand_name": ["KHONDAYA"],
            "generic_name": ["IANALUMAB-BDUX"],
            "spl_set_id": ["b91656b2-3cbd-4b69-a716-80afd2095495"]
        }
    })
}

fn product_row(app: &str, brand: &str, ingredient: &str, approved: &str) -> Value {
    json!({
        "application_number": app,
        "sponsor_name": "EXAMPLE PHARMA",
        "products": [
            {
                "product_number": "001",
                "brand_name": brand,
                "active_ingredients": [
                    { "name": ingredient, "strength": "100MG" }
                ],
                "marketing_status": "Prescription"
            }
        ],
        "submissions": [
            {
                "submission_type": "ORIG",
                "submission_number": "1",
                "submission_status": "AP",
                "submission_status_date": approved
            }
        ],
        "openfda": {
            "brand_name": [brand],
            "generic_name": [ingredient]
        }
    })
}

fn openfda_only_row(app: &str, brand: &str, generic: &str, approved: &str) -> Value {
    json!({
        "application_number": app,
        "sponsor_name": "EXAMPLE PHARMA",
        "submissions": [
            {
                "submission_type": "ORIG",
                "submission_number": "1",
                "submission_status": "AP",
                "submission_status_date": approved
            }
        ],
        "openfda": {
            "brand_name": [brand],
            "generic_name": [generic]
        }
    })
}

fn next_args(reply: &Value) -> Vec<Vec<String>> {
    reply
        .pointer("/next")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|step| {
            step.get("args").and_then(Value::as_array).map(|args| {
                args.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
        })
        .collect()
}

fn stub_multi(
    handler: impl Fn(&str) -> (u16, String) + Send + Sync + 'static,
) -> Result<(Environment, Stub), String> {
    let handler = std::sync::Arc::new(handler);
    let body_handler = std::sync::Arc::clone(&handler);
    let status_handler = handler;
    let stub = Stub::with_headers(
        &["api.fda.gov", "mychem.info"],
        |_| "application/json",
        move |request| Ok(body_handler(request).1),
        |_, bytes| bytes,
        move |request| status_handler(request).0,
        |_| String::new(),
    )?;
    let env = env_for(&stub)?;
    Ok((env, stub))
}

pub(in crate::runner) fn khondaya_stub() -> Result<(Environment, Stub), String> {
    let row = khondaya_row();
    stub_multi(move |request| {
        let line = request_line(request);
        if line.contains("/v1/query") {
            return (200, json!({"total": 0, "hits": []}).to_string());
        }
        if line.contains("/drug/drugsfda.json")
            && (line.contains("application_number%3A%22BLA761479%22")
                || (line.contains("openfda.brand_name")
                    && (line.contains("Khondaya") || line.contains("ianalumab-bdux")))
                || line.ends_with("?limit=1 HTTP/1.1"))
        {
            return (200, page_json(line, std::slice::from_ref(&row), 1));
        }
        (404, NOT_FOUND.to_owned())
    })
}

/// Newly approved brand with `products: null` is found by brand and generic name in
/// `get drug ... approvals --source drugsfda` and `search drug ... --source drugsfda`.
fn no_products() -> Check {
    let (env, stub) = khondaya_stub()?;
    let approvals = run(
        &env,
        &[
            "get",
            "drug",
            "Khondaya",
            "approvals",
            "--source",
            "drugsfda",
        ],
        0,
    )?;
    if approvals.pointer("/status") != Some(&json!("complete"))
        || approvals.pointer("/result/identity/id") != Some(&json!("BLA761479"))
        || approvals.pointer("/result/identity/name_resolution/basis") != Some(&json!("brand"))
        || approvals.pointer("/result/approvals/data/records/0/event/dates/0/date")
            != Some(&json!("2026-12-14"))
    {
        return Err(format!(
            "product-less Drugs@FDA brand lookup did not resolve BLA761479: {approvals}"
        ));
    }
    let generic = run(
        &env,
        &[
            "get",
            "drug",
            "ianalumab-bdux",
            "approvals",
            "--source",
            "drugsfda",
        ],
        0,
    )?;
    if generic.pointer("/status") != Some(&json!("complete"))
        || generic.pointer("/result/identity/id") != Some(&json!("BLA761479"))
        || generic.pointer("/result/identity/name_resolution/basis") != Some(&json!("generic"))
    {
        return Err(format!(
            "product-less Drugs@FDA generic lookup did not resolve BLA761479: {generic}"
        ));
    }
    let search = run(
        &env,
        &[
            "search",
            "drug",
            "Khondaya",
            "--source",
            "drugsfda",
            "--exact-term",
        ],
        0,
    )?;
    stub.finish()?;
    if search.pointer("/status") != Some(&json!("complete"))
        || search.pointer("/page/total") != Some(&json!(1))
        || search.pointer("/result/items/0/id") != Some(&json!("BLA761479"))
        || search.pointer("/result/items/0/name") != Some(&json!("KHONDAYA"))
    {
        return Err(format!(
            "product-less Drugs@FDA search did not return BLA761479 with KHONDAYA: {search}"
        ));
    }
    Ok(())
}

fn product_preferred_stub() -> Result<(Environment, Stub), String> {
    let ordinary = product_row("NDA099001", "BRANDPROD", "SAMPLEDRUG", "20200501");
    let prod_dual = product_row("NDA099002", "DUALBRAND", "DUALDRUG", "20200101");
    let ofda_dual = openfda_only_row("BLA761500", "DUALBRAND", "DUALDRUG", "20150101");
    stub_multi(move |request| {
        let line = request_line(request);
        if line.contains("/v1/query") {
            return (200, json!({"total": 0, "hits": []}).to_string());
        }
        if line.contains("/drug/drugsfda.json") {
            if line.contains("application_number%3A%22NDA099001%22")
                || line.contains("products.brand_name%3A%22BrandProd%22")
            {
                return (200, page_json(line, std::slice::from_ref(&ordinary), 1));
            }
            if line.contains("application_number%3A%22NDA099002%22")
                || line.contains("products.brand_name%3A%22DualBrand%22")
            {
                return (200, page_json(line, std::slice::from_ref(&prod_dual), 1));
            }
            if line.contains("application_number%3A%22BLA761500%22")
                || (line.contains("openfda.brand_name") && line.contains("DualBrand"))
            {
                return (200, page_json(line, std::slice::from_ref(&ofda_dual), 1));
            }
        }
        (404, NOT_FOUND.to_owned())
    })
}

/// Ordinary brands still match `products` directly without touching `openfda.*`, and when
/// both a product match and an `openfda`-only match exist, the product match wins.
fn product_preferred() -> Check {
    let (env, stub) = product_preferred_stub()?;
    let get_ordinary = run(
        &env,
        &[
            "get",
            "drug",
            "BrandProd",
            "approvals",
            "--source",
            "drugsfda",
        ],
        0,
    )?;
    let search_ordinary = run(
        &env,
        &[
            "search",
            "drug",
            "BrandProd",
            "--source",
            "drugsfda",
            "--exact-term",
        ],
        0,
    )?;
    let get_dual = run(
        &env,
        &[
            "get",
            "drug",
            "DualBrand",
            "approvals",
            "--source",
            "drugsfda",
        ],
        0,
    )?;
    let requests = stub.finish()?;
    if get_ordinary.pointer("/result/identity/id") != Some(&json!("NDA099001"))
        || search_ordinary.pointer("/result/items/0/id") != Some(&json!("NDA099001"))
    {
        return Err(format!(
            "ordinary brand changed: get={get_ordinary}, search={search_ordinary}"
        ));
    }
    if get_dual.pointer("/result/identity/id") != Some(&json!("NDA099002")) {
        return Err(format!(
            "product match must beat openfda-only match: {get_dual}"
        ));
    }
    if requests
        .iter()
        .any(|(_, req)| request_line(req).contains("openfda.brand_name"))
    {
        return Err(format!(
            "product-matched brands must not query openfda.brand_name: {requests:?}"
        ));
    }
    Ok(())
}

pub(in crate::runner) fn generic_stub() -> Result<(Environment, Stub), String> {
    let glucophage = product_row(
        "NDA020357",
        "GLUCOPHAGE",
        "METFORMIN HYDROCHLORIDE",
        "19950303",
    );
    let mut rows = vec![glucophage.clone()];
    for idx in 1..=14u32 {
        rows.push(product_row(
            &format!("ANDA075{idx:03}"),
            "METFORMIN HYDROCHLORIDE",
            "METFORMIN HYDROCHLORIDE",
            &format!("200201{idx:02}"),
        ));
    }
    let small_openfda = vec![
        openfda_only_row("ANDA075001", "METFORMIN", "METFORMIN", "20020101"),
        openfda_only_row("ANDA075002", "METFORMIN", "METFORMIN", "20020102"),
    ];
    stub_multi(move |request| {
        let line = request_line(request);
        if line.contains("/v1/query") {
            return (200, json!({"total": 0, "hits": []}).to_string());
        }
        if line.contains("/drug/drugsfda.json") {
            if line.contains("application_number%3A%22NDA020357%22") {
                return (200, page_json(line, std::slice::from_ref(&glucophage), 1));
            }
            if line.contains("products.brand_name.exact") {
                return (404, NOT_FOUND.to_owned());
            }
            if line.contains("products.brand_name%3A%22") {
                return (200, page_json(line, &rows, rows.len()));
            }
            if line.contains("openfda.generic_name") {
                return (200, page_json(line, &small_openfda, small_openfda.len()));
            }
        }
        (404, NOT_FOUND.to_owned())
    })
}

/// A generic name with many applications whose `products.*.exact` matches nothing (like
/// metformin -> METFORMIN HYDROCHLORIDE) keeps all 15 `products.*` word matches and never
/// stops early on a smaller `openfda.generic_name.exact` subset.
fn generic_unchanged() -> Check {
    let (env, stub) = generic_stub()?;
    let search = run(
        &env,
        &[
            "search",
            "drug",
            "METFORMIN",
            "--source",
            "drugsfda",
            "--exact-term",
        ],
        0,
    )?;
    let get = run(
        &env,
        &[
            "get",
            "drug",
            "metformin",
            "approvals",
            "--source",
            "drugsfda",
        ],
        0,
    )?;
    let requests = stub.finish()?;
    if search.pointer("/page/total") != Some(&json!(15)) {
        return Err(format!("generic search total changed from 15: {search}"));
    }
    if get.pointer("/result/identity/id") != Some(&json!("NDA020357"))
        || get.pointer("/result/identity/name_resolution/total") != Some(&json!(15))
    {
        return Err(format!("generic approvals resolution changed: {get}"));
    }
    if requests
        .iter()
        .any(|(_, req)| request_line(req).contains("openfda.generic_name"))
    {
        return Err(format!(
            "generic with product matches must not query openfda.generic_name: {requests:?}"
        ));
    }
    Ok(())
}

/// `get drug Khondaya markets --source drugsfda` finds the newly approved US record.
fn markets_no_products() -> Check {
    let (env, stub) = khondaya_stub()?;
    let reply = run(
        &env,
        &["get", "drug", "Khondaya", "markets", "--source", "drugsfda"],
        0,
    )?;
    stub.finish()?;
    if reply.pointer("/status") != Some(&json!("complete"))
        || reply.pointer("/result/markets/0/state") != Some(&json!("found"))
        || reply.pointer("/result/markets/0/record") != Some(&json!("BLA761479"))
        || reply.pointer("/result/markets/0/name") != Some(&json!("KHONDAYA"))
        || reply.pointer("/result/markets/0/holder") != Some(&json!("NOVARTIS PHARMS CORP"))
        || reply.pointer("/result/markets/0/first_approval/date") != Some(&json!("2026-12-14"))
        || reply.pointer("/result/markets/0/matches") != Some(&json!(1))
    {
        return Err(format!(
            "markets did not find newly approved product-less US record: {reply}"
        ));
    }
    Ok(())
}

fn unindexed_label_stub() -> Result<(Environment, Stub), String> {
    let label = json!({
        "id": "11111111-1111-1111-1111-111111111111",
        "set_id": "22222222-2222-2222-2222-222222222222",
        "version": "1",
        "effective_time": "20261215",
        "openfda": {
            "brand_name": ["UNINDEXEDBRAND"],
            "generic_name": ["NOVELMAB-ABCD"],
            "spl_set_id": ["22222222-2222-2222-2222-222222222222"],
            "application_number": ["BLA761888"],
            "is_original_packager": [true]
        }
    });
    stub_multi(move |request| {
        let line = request_line(request);
        if line.contains("/v1/query") {
            return (200, json!({"total": 0, "hits": []}).to_string());
        }
        if line.contains("/drug/label.json")
            && (line.contains("UnindexedBrand")
                || line.contains("22222222-2222-2222-2222-222222222222"))
        {
            return (200, page_json(line, std::slice::from_ref(&label), 1));
        }
        if line.contains("/drug/drugsfda.json") && line.ends_with("?limit=1 HTTP/1.1") {
            return (
                200,
                json!({
                    "meta": {"last_updated": DATASET_DATE, "results": {"skip": 0, "limit": 1, "total": 1}},
                    "results": [{}]
                })
                .to_string(),
            );
        }
        (404, NOT_FOUND.to_owned())
    })
}

/// When Drugs@FDA still finds nothing in `products.*` or `openfda.*`, and an openFDA label
/// for the name states an application number, `next` offers that application number.
fn label_application_next() -> Check {
    let (env, stub) = unindexed_label_stub()?;
    let get = run(
        &env,
        &[
            "get",
            "drug",
            "UnindexedBrand",
            "approvals",
            "--source",
            "drugsfda",
        ],
        1,
    )?;
    let get_expected: Vec<String> = [
        "get",
        "drug",
        "BLA761888",
        "approvals",
        "--source",
        "drugsfda",
    ]
    .map(str::to_owned)
    .to_vec();
    if get.pointer("/status") != Some(&json!("absent")) || !next_args(&get).contains(&get_expected)
    {
        return Err(format!(
            "absent approvals lookup did not offer label application number BLA761888 in next: {get}"
        ));
    }
    let search = run(
        &env,
        &["search", "drug", "UnindexedBrand", "--source", "drugsfda"],
        0,
    )?;
    let search_expected: Vec<String> = ["get", "drug", "BLA761888", "--source", "drugsfda"]
        .map(str::to_owned)
        .to_vec();
    if search.pointer("/page/total") != Some(&json!(0))
        || !next_args(&search).contains(&search_expected)
    {
        return Err(format!(
            "empty Drugs@FDA search did not offer label application number BLA761888 in next: {search}"
        ));
    }
    let markets = run(
        &env,
        &[
            "get",
            "drug",
            "UnindexedBrand",
            "markets",
            "--source",
            "drugsfda",
        ],
        1,
    )?;
    stub.finish()?;
    if markets.pointer("/status") != Some(&json!("absent"))
        || markets.pointer("/result/markets/0/state") != Some(&json!("no-record"))
        || !next_args(&markets).contains(&get_expected)
    {
        return Err(format!(
            "absent markets lookup did not offer label application number BLA761888 in next: {markets}"
        ));
    }
    Ok(())
}

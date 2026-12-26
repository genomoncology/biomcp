//! A widened miss must not start another MyChem lookup for each stated spelling.
use super::super::{
    configuration::{cached, invoke},
    launch::{Environment, fixtures},
    network_stub::Stub,
    transcript::trial,
    variant::source_environment,
};
use serde_json::{Value, json};
use std::fs;

pub(super) fn trials() -> [libtest_mimic::Trial; 5] {
    [
        trial("drug-name-search/empty-label-scope", || {
            empty_labels().map_err(Into::into)
        }),
        trial("drug-name-search/empty-ema-reads", || {
            reads(false).map_err(Into::into)
        }),
        trial("drug-name-search/empty-ema-spelling", || {
            reads(true).map_err(Into::into)
        }),
        trial("drug-name-search/empty-ema-partial", || {
            partial("ema", "drug/search-unfinished-names").map_err(Into::into)
        }),
        trial("drug-name-search/empty-recall-partial", || {
            partial("fda-drug-recall", "drug/recall-empty").map_err(Into::into)
        }),
    ]
}

fn partial(source: &str, capture: &str) -> Result<(), String> {
    let env = Environment::new().map_err(|e| e.to_string())?;
    let cache = env.root().join("case");
    let replay = fixtures().join("replies").join(capture);
    if source == "ema" {
        invoke(&env, cached(&["sync", "ema"], &cache, Some(&replay)), 0)?;
    }
    let args = [
        "--disable-sources",
        "mychem,openfda-label,chembl",
        "search",
        "drug",
        "missing",
        "--source",
        source,
    ];
    let reply = invoke(&env, cached(&args, &cache, Some(&replay)), 0)?;
    if reply.get("status") != Some(&json!("partial"))
        || reply.get("page").is_some()
        || reply.pointer("/result/total").is_some()
        || reply.pointer("/result/items") != (source == "ema").then_some(&json!([]))
        || (source != "ema" && reply.get("result").is_some())
    {
        return Err(format!("unfinished empty {source} search: {reply}"));
    }
    Ok(())
}

fn recorded_sources(spelling: bool) -> Result<Stub, String> {
    // Recorded MyChem replies reduced to the matching structure and its naming fields.
    // Serve the same EMA export as the parallel brand case. Any extra phrase read
    // receives an empty page so the counter also sees later aliases.
    let mut routes = Vec::new();
    for folder in [
        "replies/drug/ema-flags-and-disease/ema",
        "replies/drug/ema-valproic-acid/mychem",
    ] {
        let root = fixtures().join(folder);
        for file in fs::read_dir(root).map_err(|e| e.to_string())? {
            let bytes =
                fs::read(file.map_err(|e| e.to_string())?.path()).map_err(|e| e.to_string())?;
            let record: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            let url = url::Url::parse(record.get("url").and_then(Value::as_str).ok_or("URL")?)
                .map_err(|e| e.to_string())?;
            let mut value = record
                .pointer("/exchanges/0/body/value")
                .ok_or("body")?
                .clone();
            if spelling {
                // Synthetic membership: unsafe names would hit other medicines before
                // the eligible accented spelling. None belongs to the original group.
                if let Some(names) = value
                    .pointer_mut("/drugcentral/synonyms")
                    .and_then(Value::as_array_mut)
                {
                    names.extend([
                        json!("DPA"),
                        json!("Acid component of combination"),
                        json!("acide valproïque"),
                    ]);
                }
                if let Some(export) = value.as_str() {
                    value = json!(
                        export
                            .replace("Beqalzi", "DPA")
                            .replace("Romvimza", "Acid component of combination")
                            .replace("Turalio", "acide valproïque")
                    );
                }
            }
            let body = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned);
            // The disabled sources change the projected fields, not the name queried.
            let target = &url[url::Position::BeforePath..];
            let path = target.split("%20OR%20").next().ok_or("query")?;
            let path = path.split("fields=").next().ok_or("request path")?;
            routes.push((path.to_owned(), body));
        }
    }
    Stub::for_sources(
        &["www.ema.europa.eu", "mychem.info", "api.fda.gov"],
        |_| "application/json",
        move |request| {
            if let Some((_, body)) = routes.iter().find(|(path, _)| request.contains(path)) {
                return Ok(body.clone());
            }
            if request.contains("/drug/label.json?") {
                let limit = if request.contains("limit=50&") { 50 } else { 1 };
                return Ok(
                    json!({"meta":{"results":{"skip":0,"limit":limit,"total":0}},"results":[]})
                        .to_string(),
                );
            }
            if request.contains("/v1/query?") {
                return Ok(json!({"total":0,"hits":[]}).to_string());
            }
            Err(format!("unexpected request: {request}"))
        },
    )
}

fn reads(spelling: bool) -> Result<(), String> {
    let stub = recorded_sources(spelling)?;
    let env = source_environment(&stub)?;
    let args = [
        "--disable-sources",
        "openfda-label,chembl,drugsfda",
        "search",
        "drug",
        "valproic acid",
        "--source",
        "ema",
    ];
    let reply = invoke(&env, args.into_iter().map(String::from).collect(), 0)?;
    let requests = stub.finish()?;
    // The initial group includes a lookup for the salt's base molecule, valproate.
    // The only remaining read is the free-text check for the original input.
    let expected = [
        "/v1/query?q=%22valproic%20acid%22",
        "/v1/chem/NIJJYAXOARWZEE-UHFFFAOYSA-N",
        "/v1/query?q=%22valproate%22",
        "/v1/query?q=valproic%20acid&",
    ];
    let reads: Vec<_> = requests
        .iter()
        .filter(|(_, r)| r.contains("/v1/"))
        .collect();
    if reads.len() != expected.len()
        || !expected
            .iter()
            .all(|path| reads.iter().any(|(_, r)| r.contains(path)))
    {
        return Err(format!("unexpected MyChem reads: {reads:?}"));
    }
    if spelling {
        if reply.pointer("/query/exact_term") != Some(&json!(true))
            || reply.pointer("/result/items/0/id") != Some(&json!("EMEA/H/C/004832"))
            || reply.get("status") != Some(&json!("complete"))
        {
            return Err(format!("wrong EMA spelling retry: {reply}"));
        }
        return Ok(());
    }
    if reply.get("status") != Some(&json!("complete"))
        || reply.pointer("/page/total") != Some(&json!(0))
        || !reply
            .pointer("/sources/0/notices")
            .and_then(Value::as_array)
            .is_some_and(|notes| {
                notes.iter().any(|note| {
                    note.get("names")
                        .and_then(Value::as_array)
                        .is_some_and(|names| names.len() > 10)
                })
            })
    {
        return Err(format!("unexpected EMA miss: {reply}"));
    }
    Ok(())
}

fn empty_labels() -> Result<(), String> {
    let stub = recorded_sources(true)?;
    let env = source_environment(&stub)?;
    let args = [
        "--disable-sources",
        "chembl,drugsfda",
        "search",
        "drug",
        "valproic acid",
        "--source",
        "openfda-label",
        "--indication",
        "metamizole",
        "--limit",
        "1",
    ];
    let reply = invoke(&env, args.into_iter().map(String::from).collect(), 0)?;
    let requests = stub.finish()?;
    let labels: Vec<_> = requests
        .iter()
        .filter(|(_, r)| r.contains("/drug/label.json?"))
        .collect();
    // Two unscoped label reads resolve valproate. Only the four group steps
    // and one scope-only probe can carry the user's indication.
    if labels.len() != 7
        || labels
            .iter()
            .filter(|(_, r)| r.contains("metamizole"))
            .count()
            != 5
        || !labels
            .iter()
            .any(|(_, r)| r.contains("search=indications_and_usage%3A%22metamizole%22&"))
        || reply.get("status") != Some(&json!("complete"))
        || reply.pointer("/page/total") != Some(&json!(0))
    {
        return Err(format!("unexpected label requests: {reply} {labels:?}"));
    }
    Ok(())
}

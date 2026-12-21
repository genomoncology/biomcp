//! Count excluded-source computations without exporting a hook from hosted help.
use biomcp_types::{Help, ResponseBody};
use serde_json::json;
use std::ffi::OsString;

thread_local! {
    #[expect(
        clippy::disallowed_types,
        reason = "Count excluded-source computations on one test thread without cross-test state"
    )]
    pub(in crate::mcp) static EXCLUDED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[test]
fn hosted_help_computes_excluded_sources_once() {
    let root = crate::grammar::root().unwrap();
    let globals = crate::grammar::Globals {
        hosted: true,
        ..Default::default()
    };
    let settings = Ok(None);
    let fetch = Err(crate::config::StartupError::Local);
    let context = crate::command::Context::new(&globals, &fetch, &root, &settings);
    let mut pages = vec![
        vec!["help".to_owned()],
        vec!["help".to_owned(), "relations".to_owned()],
        vec!["help".to_owned(), "sources".to_owned()],
    ];
    pages.extend(
        crate::grammar::command_paths()
            .into_iter()
            .map(|(verb, entity, _)| vec!["help".to_owned(), verb.to_owned(), entity.to_owned()]),
    );
    let mut most_examples = 0;
    for page in pages {
        let args = page.iter().map(OsString::from).collect::<Vec<_>>();
        let mut outcome = crate::command::tool(&args, context).unwrap();
        EXCLUDED.with(|count| count.set(0));
        super::hosted::project(&mut outcome, context, &args, None).unwrap();
        EXCLUDED.with(|count| assert_eq!(count.get(), 1, "{page:?}"));
        let examples = outcome
            .value()
            .unwrap()
            .pointer("/result/commands")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|command| command.get("examples")?.as_array().map(Vec::len))
            .sum::<usize>();
        most_examples = most_examples.max(examples);
    }
    // A page checking several examples is what a per-example computation would multiply.
    assert!(
        most_examples > 1,
        "no hosted help page kept several examples"
    );

    let globals = crate::grammar::Globals {
        mcp_tool_mode: Some(crate::config::ToolMode::Typed),
        ..globals
    };
    let context = crate::command::Context::new(&globals, &fetch, &root, &settings);
    let params = json!({"name": "help", "arguments": {"command": "relations"}});
    EXCLUDED.with(|count| count.set(0));
    let Some(Ok(call)) = super::typed::parse(
        context,
        &params,
        crate::config::ToolMode::Typed,
        false,
        true,
    ) else {
        panic!("typed help call was refused");
    };
    let completed = super::research::execute(&call, context, true).unwrap();
    assert_eq!(completed.outcome.value().unwrap()["schema"], Help::SCHEMA);
    EXCLUDED.with(|count| assert_eq!(count.get(), 1, "typed help relations"));
}

fn typed_catalog_without_biomcp(root: &crate::grammar::Root) -> super::typed::Catalog {
    let globals = crate::grammar::Globals {
        mcp_tool_mode: Some(crate::config::ToolMode::Typed),
        ..Default::default()
    };
    let settings = Ok(None);
    let fetch = Err(crate::config::StartupError::Local);
    let context = crate::command::Context::new(&globals, &fetch, root, &settings);
    let mut catalog = super::typed::catalog(context, false).unwrap();
    catalog
        .tools
        .retain(|tool| tool.get("name").and_then(serde_json::Value::as_str) != Some("biomcp"));
    catalog
}

#[test]
fn refresh_without_biomcp_tool_projects_retryable_failure_to_typed_restart() {
    let root = crate::grammar::root().unwrap();
    let catalog = typed_catalog_without_biomcp(&root);
    let mut value = json!({
        "schema": "biomcp.article-page/14",
        "status": "failed",
        "query": {"text": "tebentafusp", "source": ["europepmc"]},
        "sources": [{"source": "europepmc", "use": "per-record", "state": "failed", "reason": "unavailable"}],
        "next": [{
            "kind": "fresh",
            "args": ["search", "article", "tebentafusp", "--source", "europepmc", "--fresh"]
        }]
    });
    let calls = super::typed::followups::project(&root, &mut value, &catalog).unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].get("kind"), Some(&json!("restart")));
    assert_eq!(calls[0].get("name"), Some(&json!("article")));
    assert_eq!(
        calls[0].pointer("/arguments/action"),
        Some(&json!("search"))
    );
    assert_eq!(
        calls[0].pointer("/arguments/search/source"),
        Some(&json!(["europepmc"]))
    );
}

#[test]
fn refresh_without_biomcp_tool_omits_stale_fresh_step() {
    let root = crate::grammar::root().unwrap();
    let catalog = typed_catalog_without_biomcp(&root);
    let mut value = json!({
        "schema": "biomcp.article-page/14",
        "status": "partial",
        "query": {"text": "tebentafusp", "source": ["europepmc"]},
        "sources": [{"source": "europepmc", "use": "per-record", "state": "stale"}],
        "next": [{
            "kind": "fresh",
            "args": ["search", "article", "tebentafusp", "--source", "europepmc", "--fresh"]
        }]
    });
    let calls = super::typed::followups::project(&root, &mut value, &catalog).unwrap();
    assert!(
        calls.is_empty(),
        "stale refresh must not emit biomcp: {calls:?}"
    );
    assert_eq!(value.get("next"), Some(&json!([])));
}

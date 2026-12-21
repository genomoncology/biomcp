//! Feature article-get: preserve short abstracts and usable excerpts on CLI and typed MCP.
use super::{
    configuration::invoke, launch::Environment, mcp, response_cases::copy_capture, transcript_trial,
};
use libtest_mimic::Trial;
use serde_json::{Value, json};

pub(super) fn trials() -> Vec<Trial> {
    vec![
        transcript_trial("article-get/abstract-budget/ordinary", || {
            batch(&"B".repeat(7_999), false).map_err(|e| e.to_string().into())
        }),
        transcript_trial("article-get/abstract-budget/quoted", || {
            batch("A \"quoted\" word ".repeat(4_300).trim_end(), true)
                .map_err(|e| e.to_string().into())
        }),
        transcript_trial("article-get/abstract-budget/doi-to-preprint", || {
            preprint().map_err(|e| e.to_string().into())
        }),
    ]
}

type Check = Result<(), Box<dyn std::error::Error>>;

fn batch(text: &str, truncated: bool) -> Check {
    let env = Environment::new()?;
    copy_capture(
        "article/get/synthetic-long",
        &env.root().join("replay"),
        |_, record| {
            if let Some(body) = record.pointer_mut("/exchanges/0/body/value")
                && let Some(xml) = body.as_str()
                && let Some((start, rest)) = xml.split_once("<Abstract>")
                && let Some((_, end)) = rest.split_once("</Abstract>")
            {
                *body = json!(format!(
                    "{start}<Abstract><AbstractText>{text}</AbstractText></Abstract>{end}"
                ));
            }
        },
    )?;
    both(&env, &["21882399", "33123537"], |items| {
        let parts = items
            .pointer("/0/answer/card/abstract_parts")
            .ok_or("missing excerpt")?;
        let excerpt = parts
            .pointer("/0/text")
            .and_then(Value::as_str)
            .ok_or("missing text")?;
        if truncated {
            assert!(
                excerpt.len() >= 7_000 && text.starts_with(excerpt),
                "kept {} bytes",
                excerpt.len()
            );
            assert!(
                serde_json::to_vec(parts)?.len() <= 8_000,
                "escaped excerpt exceeds budget"
            );
        } else {
            assert!(
                excerpt == text,
                "kept {} of {} bytes",
                excerpt.len(),
                text.len()
            );
        }
        assert_eq!(
            items.pointer("/0/abstract_truncated").is_some(),
            truncated,
            "only an excerpt should carry a truncation notice"
        );
        assert_eq!(
            items.pointer("/1/answer/card/pmid"),
            Some(&json!("33123537")),
            "second PMID missing or reordered"
        );
        assert_eq!(
            items.pointer("/1/answer/card/abstract_parts/0/text"),
            Some(&json!("Short abstract.")),
            "second PMID lost its abstract"
        );
        Ok(())
    })
}

fn preprint() -> Check {
    let env = Environment::new()?;
    copy_capture(
        "article/get/synthetic-doi-candidates",
        &env.root().join("replay"),
        |_, record| {
            if let Some(result) = record
                .pointer_mut("/exchanges/0/body/value/result")
                .and_then(Value::as_object_mut)
            {
                result.insert("abstractText".into(), json!("試験結果。".repeat(900)));
            }
        },
    )?;
    both(&env, &["10.22541/au.173561968.84978762/v1"], |items| {
        let notice = items
            .pointer("/0/abstract_truncated")
            .and_then(Value::as_str)
            .ok_or("missing preprint notice")?;
        assert!(
            notice.contains("https://europepmc.org/article/PPR/PPR1191464"),
            "{notice}"
        );
        assert!(
            notice.contains("biomcp article text PPR1191464 --part 1"),
            "{notice}"
        );
        Ok(())
    })
}

fn both(env: &Environment, input: &[&str], check: impl Fn(&Value) -> Check) -> Check {
    env.config(&json!({"mcp_tool_mode": "typed"}))?;
    let globals = env.globals(Some(&env.root().join("replay")), false);
    let mut args = vec!["get".to_owned(), "article".to_owned()];
    args.extend(input.iter().map(|id| id.to_string()));
    args.extend_from_slice(&globals);
    let cli = invoke(env, args, 0)?;
    let call = mcp::request(
        json!(1),
        "tools/call",
        json!({
            "name": "article", "arguments": {"action": "get", "get": {"input": input}}
        }),
    );
    let frames = mcp::exchange_with_globals(env, &[call], &globals)?;
    let typed = frames
        .first()
        .and_then(|frame| frame.pointer("/result/structuredContent"))
        .ok_or("missing typed article reply")?;
    for reply in [&cli, typed] {
        check(
            reply
                .pointer("/result/items")
                .ok_or("missing article items")?,
        )?;
    }
    Ok(())
}

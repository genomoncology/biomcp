//! Schema discovery generated from checked-in artifact identities.
pub(crate) mod steps;

const SCHEMAS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/schemas.rs"));

pub(crate) fn find(name: &str) -> Option<&'static str> {
    SCHEMAS
        .iter()
        .find_map(|(id, text)| (*id == name).then_some(*text))
}

const CATALOG: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/schema-catalog.rs"));
const REPLIES: &[(&str, &[&str])] = include!(concat!(env!("OUT_DIR"), "/schema-replies.rs"));

pub(crate) fn catalog() -> biomcp_types::SchemaCatalog {
    biomcp_types::SchemaCatalog {
        schemas: CATALOG
            .iter()
            .map(|(id, description)| biomcp_types::SchemaEntry {
                id: (*id).into(),
                description: (*description).into(),
            })
            .collect(),
    }
}
pub(crate) fn replies(query: &str, verb: &str, entity: &str) -> Vec<String> {
    REPLIES
        .iter()
        .find(|(id, _)| *id == query)
        .into_iter()
        .flat_map(|(_, ids)| *ids)
        .filter(|id| {
            verb != "protein"
                || id
                    .split('/')
                    .next()
                    .is_some_and(|name| name == format!("biomcp.protein-{entity}"))
        })
        .map(|id| (*id).into())
        .collect()
}

pub(crate) fn local_replies(command: &[String]) -> Vec<String> {
    use biomcp_types::{
        Health, Help, KeyCheck, KeyHelp, RegisteredKeys, ResponseBody, SchemaCatalog, StoreClean,
        SwitchableSources, SyncResult, WikiPathwaysSync,
    };
    let Some(verb) = command.first().map(String::as_str) else {
        return Vec::new();
    };
    if verb == "sync" && command.len() == 1 {
        return vec![SyncResult::SCHEMA.into(), WikiPathwaysSync::SCHEMA.into()];
    }
    let id = match verb {
        "schema" => SchemaCatalog::SCHEMA,
        // Only `help key <source>` prints key settings; `help key` and `help key check` print help.
        "help"
            if command.get(1).is_some_and(|word| word == "key")
                && command
                    .get(2)
                    .is_some_and(|word| crate::keys::names().contains(&word.as_str())) =>
        {
            KeyHelp::SCHEMA
        }
        "help" => Help::SCHEMA,
        "key" if command.get(1).is_some_and(|word| word == "check") => KeyCheck::SCHEMA,
        "key" => RegisteredKeys::SCHEMA,
        "source" => SwitchableSources::SCHEMA,
        "health" => Health::SCHEMA,
        "store" => StoreClean::SCHEMA,
        "sync" if command.get(1).is_some_and(|word| word == "wikipathways") => {
            WikiPathwaysSync::SCHEMA
        }
        "sync" => SyncResult::SCHEMA,
        _ => return Vec::new(),
    };
    vec![id.into()]
}

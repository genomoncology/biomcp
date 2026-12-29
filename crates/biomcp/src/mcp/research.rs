//! Read-only research projections over the same parsed CLI commands.
pub(crate) mod records;
mod text;
use biomcp_types::ResearchHit;
use serde_json::{Value, json};
use std::{ffi::OsString, io};

pub(super) fn tools(root: &crate::grammar::Root) -> io::Result<Vec<Value>> {
    [
        (
            "search",
            "query",
            "Search BioMCP source headers. Prefix a CLI entity and its arguments, or supply article query text.",
        ),
        (
            "fetch",
            "id",
            "Read a BioMCP record by exact search result ID. Web URLs are unsupported. Returns Markdown with source metadata.",
        ),
    ]
    .into_iter()
    .map(|(name, key, description)| {
        let output = super::output_schema::for_tool(root, name)?;
        let title = format!("{} BioMCP", super::protocol::display_name(name));
        let input_description = if key == "query" {
            "Article text or a CLI entity query."
        } else {
            "Exact ID from search results."
        };
        Ok(super::protocol::named_tool(&title, json!({"name":name,
"description":description,
"inputSchema":{"$schema":super::protocol::SCHEMA_DIALECT,"type":"object",
"properties":{key:{"type":"string","description":input_description}},
"required":[key],
"additionalProperties":false},
"outputSchema":output,

                "annotations":{"readOnlyHint":true,"destructiveHint":false,"openWorldHint":true}})))
    })
    .collect()
}
#[derive(Clone)]
pub(super) enum Projection {
    Cli,
    /// The typed `saved` tool: saved command words, or a search with `--save-as`.
    Saved,
    Search,
    Fetch(String),
}
pub(super) struct Call {
    pub(super) args: Vec<OsString>,
    pub(super) projection: Projection,
    pub(super) catalog: Option<super::typed::Catalog>,
}
pub(super) struct Completed {
    pub(super) outcome: crate::command::Outcome,
}
enum View {
    Search(Value),
    Fetch(String, ResearchHit),
}
pub(super) fn parse(params: &Value) -> Option<Call> {
    let name = params.get("name")?.as_str()?;
    let object = params.get("arguments")?.as_object()?;
    if object.len() != 1 {
        return None;
    }
    if name == "biomcp" {
        let args = object
            .get("args")?
            .as_array()?
            .iter()
            .map(|a| a.as_str().map(OsString::from))
            .collect::<Option<_>>()?;
        return Some(Call {
            args,
            projection: Projection::Cli,
            catalog: None,
        });
    }
    let key = match name {
        "search" => "query",
        "fetch" => "id",
        _ => return None,
    };
    let input = object.get(key)?.as_str()?;
    let (args, projection) = if name == "search" {
        (search_args(input), Projection::Search)
    } else {
        let mut args = vec!["get".into()];
        args.extend(shlex::split(input).unwrap_or_else(|| vec![input.into()]));
        (args, Projection::Fetch(input.into()))
    };
    Some(Call {
        args: args.into_iter().map(OsString::from).collect(),
        projection,
        catalog: None,
    })
}
fn search_args(input: &str) -> Vec<String> {
    let first = input.split_whitespace().next().unwrap_or_default();
    if crate::grammar::command_paths()
        .iter()
        .any(|(verb, entity, _)| *verb == "search" && *entity == first)
    {
        let mut args = vec!["search".into()];
        args.extend(shlex::split(input).unwrap_or_else(|| vec![input.into()]));
        args
    } else {
        vec!["search".into(), "article".into(), input.into()]
    }
}
/// The words to run, a gene's lookup when that settles no one protein, and the call as read or
/// as not read, under the name the reply says it with.
type AsRead<'a> = (
    std::borrow::Cow<'a, [OsString]>,
    Option<crate::command::Outcome>,
    Option<(&'static str, Value)>,
);

fn as_read<'a>(
    call: &'a Call,
    context: crate::command::Context<'_>,
    http: bool,
) -> io::Result<AsRead<'a>> {
    let args = std::borrow::Cow::Borrowed(call.args.as_slice());
    let Some(catalog) = call.catalog.as_ref() else {
        return Ok((args, None, None));
    };
    Ok(match super::typed::protein(catalog, context, http)? {
        None => (args, None, catalog.read_as().map(|read| ("read_as", read))),
        Some(super::typed::Protein::One(words, said)) => {
            (words.into(), None, Some(("read_as", said)))
        }
        Some(super::typed::Protein::Unsettled(outcome, words, said)) => {
            let said = said.map(|call| ("not_read", call));
            (words.into(), Some(outcome), said)
        }
    })
}

pub(super) fn execute(
    call: &Call,
    context: crate::command::Context<'_>,
    http: bool,
) -> io::Result<Completed> {
    let (args, unsettled, said) = as_read(call, context, http)?;
    // Research views have their own shape; chosen fields belong to entity searches.
    let mut outcome = if let Some(outcome) = unsettled {
        outcome
    } else if matches!(call.projection, Projection::Search | Projection::Fetch(_))
        && args
            .iter()
            .filter_map(|arg| arg.to_str())
            .any(|arg| arg == "--fields" || arg.starts_with("--fields="))
    {
        crate::command::usage_envelope(
            biomcp_types::UsageError::argument("--fields".into()),
            crate::command::Encoding::Mcp,
        )?
    } else if matches!(&call.projection, Projection::Fetch(id)
        if id.starts_with("https://") || id.starts_with("http://"))
    {
        crate::command::usage_envelope(
            biomcp_types::UsageError::Arguments(biomcp_types::UsageArguments {
                argument: Some("id".into()),
                message: Some(biomcp_types::ErrorMessage::FetchUrl),
                ..Default::default()
            }),
            crate::command::Encoding::Mcp,
        )?
    } else if matches!(call.projection, Projection::Saved) {
        crate::saved_mcp::tool(&args, context)?
    } else if http {
        crate::command::tool_http(&args, context)?
    } else {
        crate::command::tool(&args, context)?
    };
    super::hosted::project(&mut outcome, context, &args, call.catalog.as_ref())?;
    super::hosted::transport_next(&mut outcome, context, http)?;
    let view = if matches!(
        outcome.status,
        crate::exit::Status::Success | crate::exit::Status::Absent
    ) {
        let view = prepare_view(context.root, call, outcome.value()?)?;
        if view.is_none() && matches!(call.projection, Projection::Fetch(_)) {
            outcome.status = crate::exit::Status::Failed;
        }
        view
    } else {
        None
    };
    outcome.bound_choices()?;
    if let Some(catalog) = call.catalog.as_ref() {
        super::typed::prepare_with_catalog(&mut outcome, context, &args, catalog)?;
    } else {
        super::typed::prepare(&mut outcome, context, &args, http)?;
    }
    if let Some(view) = view {
        let original = std::mem::take(outcome.value_mut()?);
        *outcome.value_mut()? = render_view(view, original)?;
    }
    // A refused call isn't answered as anything.
    if let Some((said, call)) = said
        && (said == "not_read" || !matches!(outcome.status, crate::exit::Status::Usage))
    {
        super::typed::say(&mut outcome, said, call)?;
    }
    Ok(Completed { outcome })
}
// Exact record IDs are derived before the typed transport changes command spelling.
fn prepare_view(
    root: &crate::grammar::Root,
    call: &Call,
    original: &Value,
) -> io::Result<Option<View>> {
    match &call.projection {
        Projection::Cli | Projection::Saved => Ok(None),
        Projection::Search => {
            search(root, call, original.clone()).map(|value| Some(View::Search(value)))
        }
        Projection::Fetch(id) => Ok(records::fetch(entity(root, call), id, original)
            .map(|hit| View::Fetch(id.clone(), hit))),
    }
}
fn render_view(view: View, original: Value) -> io::Result<Value> {
    match view {
        View::Search(mut value) => {
            let metadata = value
                .get_mut("metadata")
                .and_then(Value::as_object_mut)
                .ok_or_else(|| io::Error::other("research search metadata"))?;
            metadata.insert("envelope".into(), original);
            Ok(value)
        }
        View::Fetch(id, hit) => {
            let text = text::render(&original)?;
            let mut metadata = original;
            if let Some(fields) = metadata.as_object_mut() {
                fields.shift_remove("result");
            }
            serde_json::to_value(biomcp_types::ResearchFetch {
                id: id.into(),
                title: text::source(hit.title.as_str())
                    .parse()
                    .map_err(io::Error::other)?,
                url: hit.url,
                text: biodata::Markdown::new(&text).map_err(io::Error::other)?,
                metadata,
            })
            .map_err(Into::into)
        }
    }
}

fn search(root: &crate::grammar::Root, call: &Call, envelope: Value) -> io::Result<Value> {
    let entity = entity(root, call);
    let rows = envelope.pointer("/result/items").and_then(Value::as_array);
    let results = rows
        .into_iter()
        .flatten()
        .filter_map(|row| records::search(entity, row, &envelope))
        .map(|hit| restrictions(hit, &call.args))
        .collect::<io::Result<Vec<_>>>()?;
    let native_rows = rows.or_else(|| envelope.pointer("/result/rows").and_then(Value::as_array));
    let returned = envelope
        .pointer("/page/returned")
        .and_then(Value::as_u64)
        .and_then(|count| usize::try_from(count).ok())
        .unwrap_or_else(|| {
            native_rows.map_or(
                usize::from(!envelope.get("result").is_none_or(Value::is_null)),
                Vec::len,
            )
        });
    let omitted_rows = returned.saturating_sub(results.len());
    serde_json::to_value(biomcp_types::ResearchSearch {
        results,
        metadata: biomcp_types::ResearchSearchMetadata {
            envelope,
            omitted_rows: u32::try_from(omitted_rows).unwrap_or(u32::MAX),
            note:
                "Rows without an exact citable get target remain available through the biomcp tool."
                    .parse()
                    .map_err(io::Error::other)?,
        },
    })
    .map_err(Into::into)
}

fn restrictions(
    mut hit: biomcp_types::ResearchHit,
    args: &[OsString],
) -> io::Result<biomcp_types::ResearchHit> {
    let mut words =
        shlex::split(hit.id.as_str()).ok_or_else(|| io::Error::other("invalid get projection"))?;
    let mut args = args.iter().filter_map(|a| a.to_str());
    while let Some(arg) = args.next() {
        if arg == "--disable-sources" {
            if let Some(value) = args.next() {
                words.extend([arg.to_owned(), value.to_owned()]);
            }
        } else if arg.starts_with("--disable-sources=") {
            words.push(arg.to_owned());
        }
    }
    hit.id = biodata::Text::new(
        &shlex::try_join(words.iter().map(String::as_str)).map_err(io::Error::other)?,
    )
    .map_err(io::Error::other)?;
    Ok(hit)
}

fn entity(root: &crate::grammar::Root, call: &Call) -> &'static str {
    match crate::grammar::parse(root, &call.args)
        .ok()
        .and_then(|parsed| parsed.action)
    {
        Some(biomcp_query::Action::Run { request, .. }) => crate::spell::command_entity(&request),
        _ => "",
    }
}

//! Decode normalized command arguments and retain grammar-owned corrections.
use super::{
    ParseInvalid, batch_ids, conflicts, disease, errors, request_arguments, rewrite, route_scope,
    sections, words,
};
use biomcp_types::Request;

pub(super) fn request(
    verb: &str,
    entity: &str,
    matches: &clap::ArgMatches,
    fields: &[String],
) -> Result<Request, ParseInvalid> {
    let value = request_arguments(verb, entity, matches)?;
    if let Some(refusal) = words::flag_input(verb, entity, &value) {
        return Err(refusal);
    }
    if let Some(refusal) = route_scope::checked(verb, entity, &value) {
        return Err(refusal);
    }
    if let Some(reader) = sections::article_text(verb, entity, &value) {
        return Ok(reader);
    }
    let command = biomcp_types::COMMANDS
        .iter()
        .find(|command| (command.verb, command.entity) == (verb, entity))
        .ok_or_else(ParseInvalid::default)?;
    // A label read with a heading as a second section always fails; name the label section.
    if let Some(invalid) = sections::label(verb, entity, &value) {
        return Err(invalid);
    }
    // A trailing word given with --section is an ID; without it, a section-shaped one is a section.
    let explicit = matches.try_get_raw("section").ok().flatten().is_some();
    let batch = batch_ids::normalize(verb, entity, &value);
    let (normalized, malformed) = batch
        .as_ref()
        .map_or((&value, false), |(v, empty)| (v, *empty));
    let request = rewrite::request(command.via, verb, entity, normalized.clone());
    if malformed {
        return Err(batch_ids::refusal(verb, entity, request, fields));
    }
    match request {
        Ok(request) => (!explicit)
            .then(|| sections::fix(verb, entity, normalized))
            .flatten()
            .or_else(|| words::unknown(verb, entity, &value, explicit))
            .map_or(Ok(request), Err),
        Err(cause) => Err(sections::fix(verb, entity, normalized)
            .or_else(|| words::unknown(verb, entity, &value, explicit))
            .or_else(|| {
                if (verb, entity) == ("get", "disease") {
                    disease::unknown_source(command.via, &value, &cause, fields)
                } else {
                    None
                }
            })
            .or_else(|| conflicts::invalid(command.via, (verb, entity), normalized, &cause, fields))
            .or_else(|| errors::source_filter(command.via, verb, entity, &value, &cause, fields))
            .unwrap_or_else(|| {
                super::validation::checked_invalid(command.via, verb, entity, normalized, &cause)
            })),
    }
}

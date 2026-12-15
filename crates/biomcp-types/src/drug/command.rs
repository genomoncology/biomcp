//! Schema-only grammar union; each selected source validates its own checked request.
/// Existing exact-ID drug gets and native WHO references share one public command.
#[derive(Debug)]
pub struct DrugGetCommand;
impl schemars::JsonSchema for DrugGetCommand {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "DrugGetCommand".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let mut schema = super::DrugGet::json_schema(generator);
        schema.insert("description".into(), "Retrieve one or up to 20 drugs by source ID, brand or generic name, with explicit source-scoped sections.".into());
        let text = generator.subschema_for::<biodata::Text>().to_value();
        if let Some(properties) = schema.get_mut("properties").and_then(|v| v.as_object_mut()) {
            let input_description = format!(
                concat!(
                    "1–20 source IDs or full brand or generic names. ",
                    "Spaces or commas; fda-dsc requires the communication UUID. Keep spaces in WHO references. Exact brands first. ",
                    "Drugs@FDA: NDA/BLA before ANDA, then first approval. EMA: first authorisation. ",
                    "Labels: own name, FDA reference, packager, newest; several products partial; or an application number. ",
                    "Others: search order. Replies list up to 5 alternatives and the total. ",
                    "UUIDs: search drug NAME --source fda-dsc. Salt forms are matched to their parent. ",
                    "A brand spelled as its ingredient is generic. USAN: {}"
                ),
                // The salt list itself stays in code (DrugNameMatch::SALT_OR_ESTER_WORDS): it
                // grew past what fits get drug's 9,000-byte help (1121, 1431 review).
                super::DrugNameMatch::NAMING_GUIDANCE,
            );
            properties.insert(
                "input".into(),
                schemars::json_schema!({
                    "description": input_description,
                    "items": text,
                    "maxItems": super::DrugBatchGet::MAX_BATCH,
                    "minItems": 1,
                    "type": "array",
                    "x-positional": 0,
                })
                .to_value(),
            );
            if let Some(section) = properties
                .get_mut("section")
                .and_then(|v| v.as_object_mut())
            {
                section.remove("x-positional");
                section.insert("x-trailing-section".into(), true.into());
            }
        }
        if let Some(source) = schema
            .get_mut("properties")
            .and_then(|p| p.get_mut("source"))
        {
            *source =
                super::DrugSource::selector_schema(super::DrugSource::supports_get).to_value();
            source["description"] = "Omit to infer the source from the section. Identity and mixed sections default to MyChem.".into();
        }
        if let Some(required) = schema.get_mut("required").and_then(|r| r.as_array_mut()) {
            required.retain(|name| name != "source");
        }
        schema.insert(
            "x-reply-query-titles".into(),
            vec![
                <super::DrugBatchGet as schemars::JsonSchema>::schema_name().into_owned(),
                <super::DrugWhoGet as schemars::JsonSchema>::schema_name().into_owned(),
                <super::DrugMarketsGet as schemars::JsonSchema>::schema_name().into_owned(),
            ]
            .into(),
        );
        schema
    }
}

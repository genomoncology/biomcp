use super::{
    compatibility::{check, check_reviewed},
    policy::{ContractKind, Reviews},
};
use serde_json::{Value, json};

#[path = "compatibility_cases/evolution.rs"]
mod evolution;

fn contract(properties: Value) -> Value {
    json!({"$id":"biodata.example/1", "type":"object", "properties":properties,
        "required":["name"], "additionalProperties":false})
}

#[test]
fn compatibility_preserves_paths_types_and_required_fields() {
    let old = contract(json!({"name":{"$ref":"#/$defs/Text"}}));
    let mut old = old;
    old["$defs"] = json!({"Text":{"type":"string"}});
    let cases = [
        (
            "optional addition",
            contract(json!({"name":{"type":"string"},"extra":{"type":"string"}})),
            true,
        ),
        ("removal", contract(json!({})), false),
        (
            "rename",
            contract(json!({"label":{"type":"string"}})),
            false,
        ),
        (
            "retyping",
            contract(json!({"name":{"type":"object"}})),
            false,
        ),
        (
            "unresolved reference",
            contract(json!({"name":{"$ref":"#/$defs/Missing"}})),
            false,
        ),
        (
            "unsupported form",
            contract(json!({"name":{"oneOf":[{"type":"string"}]}})),
            false,
        ),
        (
            "external reference",
            contract(json!({"name":{"$ref":"https://example.org/text"}})),
            false,
        ),
    ];
    for (name, new, expected) in cases {
        assert_eq!(check(&old, &new).is_ok(), expected, "{name}");
    }
    let mut new = contract(json!({"name":{"type":"string"},"extra":{"type":"string"}}));
    new["required"] = json!(["name", "extra"]);
    assert!(
        check(&old, &new).is_err(),
        "required addition breaks old inputs"
    );
    // This fixture deliberately documents a breaking rename under a new major.
    let mut new = contract(json!({"label":{"type":"object"}}));
    new["$id"] = json!("biodata.example/2");
    assert!(check(&old, &new).is_ok());
    assert!(check(&new, &old).is_err(), "major cannot decrease");
}

#[test]
fn compatibility_checks_enums_and_string_constraints() {
    let old = json!({"$id":"biodata.example/1", "type":"string", "enum":["first","second"]});
    for (values, compatible) in [
        (json!(["first", "second", "third"]), true),
        (json!(["first"]), false),
    ] {
        let mut new = old.clone();
        new["enum"] = values;
        assert_eq!(check(&old, &new).is_ok(), compatible);
    }
    let old = json!({"$id":"biodata.example/1", "type":"string", "minLength":1});
    let mut new = old.clone();
    new["minLength"] = json!(2);
    assert!(check(&old, &new).is_err());
}

#[test]
fn compatibility_refuses_assertion_siblings_on_composed_schemas() {
    let old = json!({"$id":"biodata.example/1", "type":"string", "enum":["first","second"]});
    // These assertions intersect; overwriting the referenced enum would hide
    // the removal of "second" from the accepted values.
    let new = json!({"$id":"biodata.example/1", "$ref":"#/$defs/Value",
        "$defs":{"Value":{"type":"string","enum":["first"]}},
        "enum":["first","second"]});
    assert!(check(&old, &new).is_err());

    let old = json!({"$id":"biodata.example/1", "type":["string","null"]});
    let new = json!({"$id":"biodata.example/1", "anyOf":[{"type":"string"},{"type":"null"}], "type":"string"});
    assert!(check(&old, &new).is_err(), "a sibling can exclude null");
}

#[test]
fn compatibility_preserves_patterns_and_rejects_tighter_integer_bounds() {
    let old = json!({"$id":"biodata.example/1", "type":"string", "pattern":"^a$"});
    for pattern in [json!("^b$"), json!(null)] {
        let mut new = old.clone();
        if pattern.is_null() {
            new.as_object_mut().unwrap().remove("pattern");
        } else {
            new["pattern"] = pattern;
        }
        assert!(check(&old, &new).is_err());
    }
    let old = json!({"$id":"biodata.example/1", "type":"integer", "minimum":1,"maximum":100});
    for (minimum, maximum, expected) in [
        (0, 101, true),
        (1, 100, true),
        (2, 100, false),
        (1, 99, false),
    ] {
        let mut new = old.clone();
        new["minimum"] = json!(minimum);
        new["maximum"] = json!(maximum);
        assert_eq!(check(&old, &new).is_ok(), expected);
    }
    for unsupported in [
        json!({"maximum":1.5}),
        json!({"format":"int32"}),
        json!({"exclusiveMinimum":0}),
    ] {
        let mut new = old.clone();
        new.as_object_mut()
            .unwrap()
            .extend(unsupported.as_object().unwrap().clone());
        assert!(check(&old, &new).is_err());
    }
}

#[test]
fn compatibility_tracks_array_items_and_each_tagged_variant() {
    let old = json!({"$id":"biodata.example/1","type":"array","items":{"type":"string"}});
    let mut new = old.clone();
    new["items"]["type"] = json!("integer");
    assert!(check(&old, &new).is_err());
    fn branch(tag: &str, fields: Value) -> Value {
        let mut properties = fields.as_object().unwrap().clone();
        properties.insert("resolution".into(), json!({"type":"string","const":tag}));
        json!({"type":"object","properties":properties,"required":["resolution"],"additionalProperties":false})
    }
    let old = json!({"$id":"biodata.example/1","oneOf":[branch("a", json!({"name":{"type":"string"}})), branch("b",json!({"name":{"type":"string"}}))]});
    let reordered = json!({"$id":"biodata.example/1","oneOf":[branch("b",json!({"name":{"type":"string"}})),branch("a",json!({"name":{"type":"string"}}))]});
    assert!(check(&old, &reordered).is_ok());
    let removed = json!({"$id":"biodata.example/1","oneOf":[branch("a",json!({})),branch("b",json!({"name":{"type":"string"}}))]});
    assert!(check(&old, &removed).is_err());
    let retyped = json!({"$id":"biodata.example/1","oneOf":[branch("a",json!({"name":{"type":"integer"}})),branch("b",json!({"name":{"type":"string"}}))]});
    assert!(check(&old, &retyped).is_err());
}

#[test]
fn compatibility_preserves_consumed_boolean_and_array_bounds() {
    let old = json!({"$id":"biodata.example/1","type":"array","minItems":1,"maxItems":20,"items":{"type":"boolean"}});
    assert!(check(&old, &old).is_ok());
    for (key, value) in [("minItems", json!(2)), ("maxItems", json!(19))] {
        let mut new = old.clone();
        new[key] = value;
        assert!(check(&old, &new).is_err());
    }
    let mut relaxed = old.clone();
    relaxed["minItems"] = json!(0);
    relaxed["maxItems"] = json!(21);
    assert!(check(&old, &relaxed).is_ok());
}

#[test]
fn selector_unions_accept_only_required_lists_and_detect_narrowing() {
    let base = json!(
        {"$id":"biodata.example/1","type":"object","properties":{"query":{"type":"string"},"band":{"type":"string"}},
        "anyOf":[{"required":["query"]},{"required":["band"]}]}
    );
    assert!(check(&base, &base).is_ok());
    let mut narrow = base.clone();
    narrow["anyOf"] = json!([{"required":["query"]}]);
    assert!(check(&base, &narrow).is_err());
    assert!(check(&narrow, &base).is_ok());
    // Required query inputs already satisfy an added query-or-filter selector.
    let mut required = base.clone();
    required.as_object_mut().unwrap().remove("anyOf");
    required["required"] = json!(["query"]);
    assert!(check(&required, &base).is_ok());
    let mut unrelated = base.clone();
    unrelated["anyOf"] = json!([{"required":["band"]}]);
    assert!(check(&required, &unrelated).is_err());
    assert!(check_reviewed(&required, &base, ContractKind::Reply, &Reviews::default()).is_err());
    let referenced = |contract: &Value| json!({"$id":"biodata.example/1", "$defs":{"Search":contract}, "$ref":"#/$defs/Search"});
    assert!(check(&referenced(&base), &referenced(&narrow)).is_err());
    for branches in [
        json!([]),
        json!([{"required":[]}]),
        json!([{"required":["missing"]}]),
        json!([{"required":["query"], "type":"object"}]),
        json!([{"properties":{}}]),
    ] {
        let mut invalid = base.clone();
        invalid["anyOf"] = branches;
        assert!(check(&invalid, &invalid).is_err());
    }
}

#[test]
fn compatibility_checks_consumed_decimal_bounds_and_section_annotation() {
    let old = json!({"$id":"biodata.example/1","type":"number","format":"double","minimum":-2.5,"maximum":3.25});
    assert!(check(&old, &old).is_ok());
    for (minimum, maximum, expected) in [(-3.0, 4.0, true), (-2.0, 3.25, false), (-2.5, 3.0, false)]
    {
        let mut new = old.clone();
        new["minimum"] = json!(minimum);
        new["maximum"] = json!(maximum);
        assert_eq!(check(&old, &new).is_ok(), expected);
    }
    for name in [
        "x-trailing-section",
        "x-comma-separated",
        "x-identifier",
        "x-kept",
    ] {
        let mut annotation =
            json!({"$id":"biodata.example/1","type":"array","items":{"type":"string"}});
        annotation[name] = json!(true);
        assert!(check(&annotation, &annotation).is_ok());
        annotation[name] = json!("all");
        assert!(check(&annotation, &annotation).is_err());
    }
}

#[test]
fn compatibility_preserves_markdown_rendering_contract() {
    let plain = json!({"$id":"biodata.example/1", "type":"string"});
    let mut markdown = plain.clone();
    markdown["format"] = json!("markdown");
    assert!(check(&plain, &markdown).is_ok());
    assert!(check(&markdown, &plain).is_err());
    assert!(check(&markdown, &markdown).is_ok());
}

#[test]
fn cli_flag_annotations_are_metadata_with_checked_shape() {
    let old = contract(json!({"name":{"type":"string"}}));
    let new = contract(
        json!({"name":{"type":"string", "x-cli-flags":{"include-retracted":"include", "exclude-retracted":"exclude"}}}),
    );
    assert!(check(&old, &new).is_ok());
    for flags in [
        json!(true),
        json!({}),
        json!({"--bad":"include"}),
        json!({"include":false}),
        json!({"include":""}),
    ] {
        let invalid = contract(json!({"name":{"type":"string", "x-cli-flags":flags}}));
        assert!(check(&old, &invalid).is_err());
    }
}

#[test]
fn compatibility_checks_unique_array_items_without_waiving_versions() {
    let old = contract(json!({"rows":{"type":"array","items":{"type":"string"}}}));
    let mut unique = old.clone();
    unique["properties"]["rows"]["uniqueItems"] = json!(true);
    assert!(check(&unique, &unique).is_ok());
    assert!(check(&old, &unique).is_err());
    assert!(check(&unique, &old).is_ok());
    unique["$id"] = json!("biodata.example/2");
    assert!(check(&old, &unique).is_ok());
    unique["properties"]["rows"]["uniqueItems"] = json!("true");
    assert!(check(&unique, &unique).is_err());
}

#[test]
fn compatibility_checks_native_gene_maps_signed_positions_and_impossible_elements() {
    let old = json!(
        {"$id":"biodata.example/1","type":"object","properties":{"genes":{"type":"object","propertyNames":{"type":"string",
        "pattern":"^[A-Z]+$"},"additionalProperties":{"type":"string"}},"position":{"type":"integer","format":"int64","minimum":-1},
        "empty":{"type":"array","items":false}}}
    );
    assert!(super::compatibility::check(&old, &old).is_ok());
    for changed in [
        json!({"type":"integer"}),
        json!({"type":"string","minLength":2}),
    ] {
        let mut new = old.clone();
        new["properties"]["genes"]["additionalProperties"] = changed;
        assert!(super::compatibility::check(&old, &new).is_err());
    }
    let mut changed = old.clone();
    changed["properties"]["position"]["minimum"] = json!(0);
    assert!(super::compatibility::check(&old, &changed).is_err());
    let mut changed = old.clone();
    changed["properties"]["genes"]["propertyNames"]["pattern"] = json!("^[A-Z]{2}$");
    assert!(super::compatibility::check(&old, &changed).is_err());
    let pattern = json!({"$id":"biodata.example/1","type":"object","patternProperties":{"^[A-Z]+$":{"type":"string"}},"additionalProperties":false});
    assert!(super::compatibility::check(&pattern, &pattern).is_ok());
    let mut changed = pattern.clone();
    changed["patternProperties"]["^[A-Z]+$"] = json!({"type":"integer"});
    assert!(super::compatibility::check(&pattern, &changed).is_err());
    let mut changed = pattern.clone();
    changed["patternProperties"]["X"] = json!({"type":"string"});
    assert!(super::compatibility::check(&pattern, &changed).is_err());
    let impossible = json!({"$id":"biodata.example/1","type":"array","items":{"not":{}}});
    assert!(super::compatibility::check(&impossible, &impossible).is_ok());
    for negation in [
        json!({"not":{"type":"string"}}),
        json!({"not":{},"type":"string"}),
    ] {
        let mut changed = impossible.clone();
        changed["items"] = negation;
        assert!(super::compatibility::check(&impossible, &changed).is_err());
    }
    let unrestricted_keys = json!({"$id":"biodata.example/1","type":"object","propertyNames":true});
    let mut no_keys = unrestricted_keys.clone();
    no_keys["propertyNames"] = json!(false);
    assert!(
        check(&unrestricted_keys, &no_keys).is_err(),
        "false propertyNames forbids every nonempty object"
    );
    let loose = json!({"$id":"biodata.example/1","type":"object","additionalProperties":true});
    for changed in [
        json!({"$id":"biodata.example/1","type":"object","additionalProperties":{"type":"string"}}),
        json!({"$id":"biodata.example/1","type":"object","propertyNames":{"type":"string","pattern":"X"}}),
    ] {
        assert!(super::compatibility::check(&loose, &changed).is_err());
    }
}

#[test]
fn compatibility_preserves_standard_string_format_annotations_and_assertions() {
    let plain = json!({"$id":"biodata.example/1", "type":"string", "pattern":"^x"});
    for format in ["date", "date-time", "uri", "uri-reference"] {
        let mut annotated = plain.clone();
        annotated["format"] = json!(format);
        // Draft 2020-12 uses the format annotation vocabulary by default.
        assert!(check(&plain, &annotated).is_ok());
        assert!(check(&annotated, &annotated).is_ok());
        assert!(check(&annotated, &plain).is_err());
        let mut narrowed = annotated.clone();
        narrowed["minLength"] = json!(2);
        assert!(check(&plain, &narrowed).is_err());
        narrowed = annotated.clone();
        narrowed["pattern"] = json!("^xx");
        assert!(check(&plain, &narrowed).is_err());
        narrowed = annotated.clone();
        narrowed["type"] = json!("integer");
        assert!(check(&narrowed, &narrowed).is_err());
        narrowed = annotated.clone();
        narrowed["format"] = json!(if format == "uri" {
            "uri-reference"
        } else {
            "uri"
        });
        assert!(check(&annotated, &narrowed).is_err());
    }
}

#[test]
fn compatibility_accepts_rfc_annotations_beside_string_references_without_assertion_siblings() {
    for old in [
        json!({"$id":"biodata.example/1", "$ref":"#/$defs/Text",
            "$defs":{"Text":{"type":"string","minLength":1}}}),
        json!({"$id":"biodata.example/1", "anyOf":[{"$ref":"#/$defs/Text"},{"type":"null"}],
            "$defs":{"Text":{"type":"string","minLength":1}}}),
    ] {
        for format in ["date", "date-time", "uri", "uri-reference"] {
            let mut new = old.clone();
            new["format"] = json!(format);
            assert!(check(&old, &new).is_ok());
            assert!(check(&new, &old).is_err());
            new["minLength"] = json!(2);
            assert!(check(&old, &new).is_err());
        }
        let mut unknown = old.clone();
        unknown["format"] = json!("unchecked");
        assert!(check(&old, &unknown).is_err());
    }
}

#[test]
fn compatibility_preserves_each_disjoint_scalar_branch() {
    let old = json!({"$id":"biodata.example/1", "anyOf":[
        {"$ref":"#/$defs/Finite"},
        {"type":"object","properties":{"kind":{"type":"string","enum":["nan","positive_infinity","negative_infinity"]}},
         "required":["kind"],"additionalProperties":false}],
        "$defs":{"Finite":{"type":"number","format":"double"}}});
    assert!(check(&old, &old).is_ok());
    let mut reordered = old.clone();
    reordered["anyOf"].as_array_mut().unwrap().reverse();
    assert!(check(&old, &reordered).is_ok());
    let mut number_narrowed = old.clone();
    number_narrowed["$defs"]["Finite"]["minimum"] = json!(0);
    assert!(check(&old, &number_narrowed).is_err());
    let mut object_narrowed = old.clone();
    object_narrowed["anyOf"][1]["properties"]["kind"]["enum"] = json!(["nan"]);
    assert!(check(&old, &object_narrowed).is_err());
    for unsupported in [
        json!([{"type":"number"},{"type":"string"}]),
        json!([{"type":"object"},{"type":"object"}]),
        json!([{"type":"number"},{"type":"object"},{"type":"null"}]),
    ] {
        let mut new = old.clone();
        new["anyOf"] = unsupported;
        assert!(check(&new, &new).is_err());
    }
}

#[test]
fn compatibility_keeps_source_date_and_timestamp_object_constraints() {
    let old = json!({"$id":"biodata.example/1", "anyOf":[
        {"type":"string","pattern":"^[0-9]{4}$"},
        {"type":"object","properties":{"value":{"type":"string","format":"date-time"}},
            "required":["value"]}]});
    assert!(check(&old, &old).is_ok());
    let mut reordered = old.clone();
    reordered["anyOf"].as_array_mut().unwrap().reverse();
    assert!(check(&old, &reordered).is_ok());
    for index in [0, 1] {
        let mut removed = old["anyOf"][index].clone();
        removed["$id"] = json!("biodata.example/1");
        assert!(check(&old, &removed).is_err(), "union branch disappeared");
    }
    let mut narrowed = old.clone();
    narrowed["anyOf"][0]["pattern"] = json!("^2024$");
    assert!(
        check(&old, &narrowed).is_err(),
        "date branch narrowed within a major"
    );
    narrowed = old.clone();
    narrowed["anyOf"][1]["properties"]["value"]["minLength"] = json!(30);
    assert!(
        check(&old, &narrowed).is_err(),
        "timestamp object branch narrowed within a major"
    );
    narrowed["$id"] = json!("biodata.example/2");
    assert!(
        check(&old, &narrowed).is_ok(),
        "valid successor was rejected"
    );
}

#[test]
fn compatibility_checks_string_length_caps() {
    let uncapped = json!({"$id":"biodata.example/1", "type":"string"});
    let mut capped = uncapped.clone();
    capped["maxLength"] = json!(100);
    assert!(
        check(&uncapped, &capped).is_err(),
        "a new cap narrows admission"
    );
    for (limit, expected) in [(99, false), (100, true), (101, true)] {
        let mut new = capped.clone();
        new["maxLength"] = json!(limit);
        assert_eq!(check(&capped, &new).is_ok(), expected, "maxLength {limit}");
    }
    assert!(
        check(&capped, &uncapped).is_ok(),
        "removing a cap widens admission"
    );
    capped["$id"] = json!("biodata.example/2");
    assert!(
        check(&uncapped, &capped).is_ok(),
        "a new major permits narrowing"
    );
    capped["maxLength"] = json!(-1);
    assert!(
        check(&uncapped, &capped).is_err(),
        "negative caps are malformed"
    );
}

#[test]
fn enum_field_scope_is_checked_metadata_without_a_schema_major_change() {
    let old = json!({"$id":"biodata.example/1", "type":"string", "enum":["WITHDRAWN","Withdrawn"]});
    let mut new = old.clone();
    new["x-enum-by-field"] = json!({"field":"source", "default":"registry", "choices":{
        "registry":["WITHDRAWN"], "other":["Withdrawn"]
    }});
    assert!(check(&old, &new).is_ok());
    for scope in [
        json!(true),
        json!({"field":"source", "default":"missing", "choices":{"registry":["WITHDRAWN"]}}),
        json!({"field":"source", "default":"registry", "choices":{"registry":["invented"]}}),
        json!({"field":"", "default":"registry", "choices":{"registry":["WITHDRAWN"]}}),
    ] {
        new["x-enum-by-field"] = scope;
        assert!(check(&old, &new).is_err());
    }
}

#[test]
fn representation_conflicts_are_checked_as_part_of_the_schema() {
    let before = json!({
        "$id":"biodata.example/1","type":"object",
        "properties":{"build":{"type":"string"},"assembly":{"type":"string"}}
    });
    let mut constrained = before.clone();
    constrained["not"] = json!({"anyOf":[{
        "properties":{"assembly":{"enum":["NCBI36","GRCh38"]},"build":{"const":"GRCh37"}},
        "required":["build","assembly"]
    }]});
    assert!(check(&constrained, &constrained).is_ok());
    assert!(check(&before, &constrained).is_err());
    assert!(check(&constrained, &before).is_err());
    let mut changed = constrained.clone();
    changed["not"]["anyOf"][0]["properties"]["build"]["const"] = json!("GRCh38");
    assert!(check(&constrained, &changed).is_err());
    constrained["$id"] = json!("biodata.example/2");
    assert!(check(&before, &constrained).is_ok());
}

#[test]
fn ref_pattern_sibling_is_compared_separately_from_target_pattern() {
    let make = |id: &str, target: &str, sibling: Option<&str>| {
        let mut transcript = json!({"$ref": "#/$defs/TranscriptId"});
        if let Some(pat) = sibling {
            transcript["pattern"] = json!(pat);
        }
        json!({
            "$id": id,
            "$defs": {"TranscriptId": {"type": "string", "pattern": target}},
            "type": "object",
            "properties": {"transcript": transcript},
            "required": ["transcript"]
        })
    };
    let target = "^NM_[0-9]+(\\.[0-9]+)?$";
    let base = make("biodata.example/1", target, Some("\\.[0-9]+$"));
    let tightened = make("biodata.example/1", target, Some("\\.[1-9][0-9]*$"));
    let loosened = make("biodata.example/1", target, Some("\\.[0-9]*$"));
    let removed = make("biodata.example/1", target, None);
    let target_changed = make(
        "biodata.example/1",
        "^ENST[0-9]+(\\.[0-9]+)?$",
        Some("\\.[0-9]+$"),
    );
    assert!(check(&base, &base).is_ok(), "unchanged schema passes");
    assert!(check(&base, &tightened).is_err(), "tightening fails");
    assert!(check(&base, &loosened).is_err(), "loosening fails");
    assert!(check(&base, &removed).is_err(), "removing sibling fails");
    assert!(check(&removed, &base).is_err(), "adding sibling fails");
    assert!(
        check(&base, &target_changed).is_err(),
        "changed $ref target pattern fails with sibling present"
    );
    let mut unsupported_sibling = base.clone();
    unsupported_sibling["properties"]["transcript"]["minLength"] = json!(3);
    assert!(
        check(&unsupported_sibling, &unsupported_sibling).is_err(),
        "non-pattern sibling of $ref stays refused"
    );
    let unsupported_anyof = json!({
        "$id": "biodata.example/1",
        "anyOf": [{"type": "string"}, {"type": "null"}],
        "pattern": "\\.[0-9]+$"
    });
    assert!(
        check(&unsupported_anyof, &unsupported_anyof).is_err(),
        "pattern sibling on anyOf stays refused"
    );
    let saved_old = make("biomcp.saved-example/1", target, Some("\\.[0-9]+$"));
    let saved_removed = make("biomcp.saved-example/1", target, None);
    assert!(
        check(&saved_old, &saved_removed).is_err(),
        "saved schema rejects removing $ref pattern sibling"
    );
    assert!(
        check(&saved_removed, &saved_old).is_err(),
        "saved schema rejects adding $ref pattern sibling"
    );
}

fn selector_schema(id: &str, any_of: Option<Value>) -> Value {
    let mut schema = json!({
        "$id": id,
        "$defs": {
            "Disease": {
                "type": "object",
                "properties": {"name": {"type": "string"}},
                "required": ["name"]
            }
        },
        "type": "object",
        "properties": {
            "disease": {"anyOf": [{"$ref": "#/$defs/Disease"}, {"type": "null"}]},
            "notes": {"type": "array", "items": {"type": "string"}},
            "molecule": {"anyOf": [{"type": "string"}, {"type": "null"}]}
        }
    });
    if let (Some(object), Some(branches)) = (schema.as_object_mut(), any_of) {
        object.insert("anyOf".into(), branches);
    }
    schema
}

#[test]
fn selector_branch_property_refinements_are_checked_exactly() {
    let branches = json!([
        {"required": ["disease"], "properties": {"disease": {"type": "object", "description": "Named disease."}}},
        {"required": ["notes"], "properties": {"notes": {"minItems": 1, "description": "At least one note."}}}
    ]);
    let base = selector_schema("biodata.example/1", Some(branches));
    let mut reworded = base.clone();
    reworded["anyOf"][0]["properties"]["disease"]["description"] = json!("Changed wording.");
    let mut tightened = base.clone();
    tightened["anyOf"][1]["properties"]["notes"]["minItems"] = json!(2);
    let mut type_changed = base.clone();
    type_changed["anyOf"][0]["properties"]["disease"]["type"] = json!("string");
    let removed_props = selector_schema(
        "biodata.example/1",
        Some(json!([
            {"required": ["disease"], "properties": {"disease": {"type": "object"}}},
            {"required": ["notes"]}
        ])),
    );
    let removed_anyof = selector_schema("biodata.example/1", None);
    assert!(check(&base, &base).is_ok(), "unchanged selector passes");
    assert!(check(&base, &reworded).is_ok(), "description change passes");
    assert!(check(&base, &tightened).is_err(), "tightening fails");
    assert!(check(&tightened, &base).is_err(), "loosening fails");
    assert!(check(&base, &type_changed).is_err(), "type change fails");
    assert!(check(&base, &removed_props).is_err(), "removing fails");
    assert!(check(&removed_props, &base).is_err(), "adding fails");
    assert!(
        check(&base, &removed_anyof).is_err(),
        "removing selector with refinements fails"
    );
    assert!(
        check(&removed_anyof, &base).is_err(),
        "adding selector with refinements fails"
    );
}

#[test]
fn selector_branch_refinements_reject_unsupported_keywords_and_saved_drift() {
    let branches = json!([
        {"required": ["disease"], "properties": {"disease": {"type": "object"}}},
        {"required": ["notes"], "properties": {"notes": {"minItems": 1}}}
    ]);
    for bad_branch in [
        json!({"required": ["disease"], "properties": {"disease": {"minLength": 1}}}),
        json!({"required": ["disease"], "properties": {"notes": {"minItems": 1}}}),
        json!({"required": ["disease"], "properties": {"missing": {"type": "object"}}}),
        json!({"required": ["disease"], "properties": {}}),
        json!({"required": ["disease"], "properties": {"disease": {"description": "only"}}}),
        json!({"required": ["disease"], "properties": {"disease": {"type": "object"}}, "additionalProperties": false}),
    ] {
        let invalid = selector_schema("biodata.example/1", Some(json!([bad_branch])));
        assert!(
            check(&invalid, &invalid).is_err(),
            "unsupported selector refinement stays refused: {invalid}"
        );
    }
    let saved_old = selector_schema("biomcp.saved-example/1", Some(branches));
    assert!(
        check(&saved_old, &saved_old).is_ok(),
        "unchanged saved selector passes"
    );
    let saved_removed = selector_schema(
        "biomcp.saved-example/1",
        Some(json!([
            {"required": ["disease"], "properties": {"disease": {"type": "object"}}},
            {"required": ["notes"]}
        ])),
    );
    assert!(
        check(&saved_old, &saved_removed).is_err(),
        "saved schema rejects removing selector refinement"
    );
    assert!(
        check(&saved_removed, &saved_old).is_err(),
        "saved schema rejects adding selector refinement"
    );
}

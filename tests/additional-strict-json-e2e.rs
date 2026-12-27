//! Additional strict-ingress tests: duplicate keys, floats, schema
//! enforcement, the wire-size budget, and the WIT/TypeSpec field extractors.
use atto_actor_contract_conformance::{
    decode_and_validate, typespec_fields, wit_fields, MAX_WIRE_BYTES,
};
use serde_json::json;

fn schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["name", "age"],
        "properties": {
            "name": {"type": "string"},
            "age": {"type": "integer", "minimum": 0}
        },
        "additionalProperties": false
    })
}

#[test]
fn valid_payload_round_trips() {
    let value = decode_and_validate(br#"{"name":"Ada","age":36}"#, &schema()).unwrap();
    assert_eq!(value["name"], "Ada");
    assert_eq!(value["age"], 36);
}

#[test]
fn duplicate_keys_and_floats_are_rejected() {
    assert!(decode_and_validate(br#"{"name":"Ada","name":"Bob","age":1}"#, &schema()).is_err());
    assert!(decode_and_validate(br#"{"name":"Ada","age":1.5}"#, &schema()).is_err());
    assert!(decode_and_validate(br#"{"name":"Ada","age":1e2}"#, &schema()).is_err());
}

#[test]
fn schema_violations_and_trailing_data_are_rejected() {
    assert!(
        decode_and_validate(br#"{"name":"Ada"}"#, &schema()).is_err(),
        "missing required"
    );
    assert!(
        decode_and_validate(br#"{"name":"Ada","age":-1}"#, &schema()).is_err(),
        "below minimum"
    );
    assert!(
        decode_and_validate(br#"{"name":"Ada","age":1,"extra":true}"#, &schema()).is_err(),
        "additional property"
    );
    assert!(decode_and_validate(br#"{"name":"Ada","age":1} garbage"#, &schema()).is_err());
    assert!(
        decode_and_validate(br#"[1,2,3]"#, &schema()).is_err(),
        "top level must be an object"
    );
}

#[test]
fn oversized_payload_is_rejected_before_parsing() {
    let payload = vec![b' '; MAX_WIRE_BYTES + 1];
    assert!(decode_and_validate(&payload, &schema()).is_err());
}

#[test]
fn wit_and_typespec_extractors_report_fields() {
    let wit = "package test:api;\nrecord Person {\n  name: string,\n  age: u32,\n}\n";
    let fields = wit_fields(wit, "Person");
    assert_eq!(fields.get("name").map(String::as_str), Some("string"));
    assert_eq!(fields.get("age").map(String::as_str), Some("u32"));
    assert_eq!(fields.len(), 2);

    let tsp = "model Person {\n  name: string;\n  age: int32;\n  age: int64;\n}\n";
    let fields = typespec_fields(tsp);
    assert!(fields["name"].contains("string"));
    assert!(fields["age"].contains("int32") && fields["age"].contains("int64"));
}

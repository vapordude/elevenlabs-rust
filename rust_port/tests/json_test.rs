use rust_port::json::{emit, parse, Value};

#[test]
fn test_parse_null() {
    assert_eq!(parse("null").unwrap(), Value::Null);
}

#[test]
fn test_parse_bool() {
    assert_eq!(parse("true").unwrap(), Value::Bool(true));
    assert_eq!(parse("false").unwrap(), Value::Bool(false));
}

#[test]
fn test_parse_number() {
    assert_eq!(parse("42").unwrap(), Value::Number(42.0));
    assert_eq!(parse("-42").unwrap(), Value::Number(-42.0));
    assert_eq!(parse("3.14").unwrap(), Value::Number(3.14));
    assert_eq!(parse("-3.14").unwrap(), Value::Number(-3.14));
    assert_eq!(parse("1e3").unwrap(), Value::Number(1000.0));
    assert_eq!(parse("1E3").unwrap(), Value::Number(1000.0));
}

#[test]
fn test_parse_string() {
    assert_eq!(
        parse(r#""hello""#).unwrap(),
        Value::String("hello".to_string())
    );
    assert_eq!(
        parse(r#""he\"llo""#).unwrap(),
        Value::String("he\"llo".to_string())
    );
    assert_eq!(parse(r#""\n""#).unwrap(), Value::String("\n".to_string()));
    assert_eq!(
        parse(r#""\u0041""#).unwrap(),
        Value::String("A".to_string())
    );
}

#[test]
fn test_parse_array() {
    assert_eq!(
        parse(r#"[1, "two", true, null]"#).unwrap(),
        Value::Array(vec![
            Value::Number(1.0),
            Value::String("two".to_string()),
            Value::Bool(true),
            Value::Null,
        ])
    );
}

#[test]
fn test_parse_object() {
    if let Value::Object(obj) = parse(r#"{"a": 1, "b": "two"}"#).unwrap() {
        assert_eq!(obj.get("a").unwrap(), &Value::Number(1.0));
        assert_eq!(obj.get("b").unwrap(), &Value::String("two".to_string()));
    } else {
        panic!("Expected object");
    }
}

#[test]
fn test_emit_roundtrip() {
    let json_str = r#"{"arr":[1,"two",true,null],"num":42,"str":"he\"llo"}"#;
    let parsed = parse(json_str).unwrap();
    let emitted = emit(&parsed);
    let parsed_again = parse(&emitted).unwrap();
    assert_eq!(parsed, parsed_again);
}

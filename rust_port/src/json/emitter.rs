use super::value::Value;

pub fn emit(value: &Value) -> String {
    let mut out = String::new();
    emit_internal(value, &mut out);
    out
}

fn emit_internal(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&n.to_string()),
        Value::String(s) => {
            out.push('"');
            for c in s.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    '\x08' => out.push_str("\\b"),
                    '\x0C' => out.push_str("\\f"),
                    _ if c.is_control() => {
                        out.push_str(&format!("\\u{:04x}", c as u32));
                    }
                    _ => out.push(c),
                }
            }
            out.push('"');
        }
        Value::Array(arr) => {
            out.push('[');
            for (i, v) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                emit_internal(v, out);
            }
            out.push(']');
        }
        Value::Object(obj) => {
            out.push('{');
            let mut first = true;
            for (k, v) in obj {
                if !first {
                    out.push(',');
                }
                first = false;

                out.push('"');
                out.push_str(&k.replace('\\', "\\\\").replace('"', "\\\""));
                out.push('"');
                out.push(':');
                emit_internal(v, out);
            }
            out.push('}');
        }
    }
}

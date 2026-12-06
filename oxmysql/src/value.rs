//! Query parameters: placing them in a text query the way mysql2 does
//! (sqlstring), binding them to a prepared statement, and the argument
//! rules of oxmysql (positional and named placeholders).

use std::fmt::Write as _;

use rmpv::Value;

use crate::proto::*;

/// A parameter bound to a prepared statement.
#[derive(Clone, Debug, PartialEq)]
pub enum Param {
    Null,
    Bool(bool),
    Int(i64),
    UInt(u64),
    Float(f64),
    Str(String),
    Bytes(Vec<u8>),
}

impl Param {
    pub fn from_value(value: &Value) -> Param {
        match value {
            Value::Nil => Param::Null,
            Value::Boolean(b) => Param::Bool(*b),
            Value::Integer(i) => match i.as_i64() {
                Some(v) => Param::Int(v),
                None => Param::UInt(i.as_u64().unwrap_or(0)),
            },
            Value::F32(f) => Param::Float(f64::from(*f)),
            Value::F64(f) => Param::Float(*f),
            Value::String(s) => Param::Str(String::from_utf8_lossy(s.as_bytes()).into_owned()),
            Value::Binary(b) => Param::Bytes(b.clone()),
            // mysql2 sends other objects as JSON.
            Value::Array(_) | Value::Map(_) => Param::Str(to_json(value)),
            Value::Ext(..) => Param::Null,
        }
    }

    /// The type sent for the parameter, and whether it is unsigned.
    pub fn binary_type(&self) -> (u8, bool) {
        match self {
            Param::Null => (T_NULL, false),
            Param::Bool(_) => (T_TINY, false),
            Param::Int(_) => (T_LONGLONG, false),
            Param::UInt(_) => (T_LONGLONG, true),
            Param::Float(_) => (T_DOUBLE, false),
            Param::Str(_) => (T_VAR_STRING, false),
            Param::Bytes(_) => (T_BLOB, false),
        }
    }

    pub fn write_binary(&self, out: &mut Vec<u8>) {
        match self {
            Param::Null => {}
            Param::Bool(b) => out.push(u8::from(*b)),
            Param::Int(v) => out.extend_from_slice(&v.to_le_bytes()),
            Param::UInt(v) => out.extend_from_slice(&v.to_le_bytes()),
            Param::Float(v) => out.extend_from_slice(&v.to_le_bytes()),
            Param::Str(s) => put_lenenc_bytes(out, s.as_bytes()),
            Param::Bytes(b) => put_lenenc_bytes(out, b),
        }
    }
}

/// JSON of a value, as `JSON.stringify` gives it after the JS runtime
/// decoded it.
pub fn to_json(value: &Value) -> String {
    fn write(out: &mut String, value: &Value) {
        match value {
            Value::Nil | Value::Ext(..) => out.push_str("null"),
            Value::Boolean(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Integer(i) => {
                let _ = write!(out, "{i}");
            }
            Value::F32(f) => out.push_str(&js_number(f64::from(*f))),
            Value::F64(f) => {
                if f.is_finite() {
                    out.push_str(&js_number(*f));
                } else {
                    out.push_str("null");
                }
            }
            Value::String(s) => {
                let s = String::from_utf8_lossy(s.as_bytes());
                out.push_str(&serde_json::to_string(s.as_ref()).unwrap_or_default());
            }
            Value::Binary(b) => {
                // A Buffer: {"type":"Buffer","data":[...]}
                out.push_str("{\"type\":\"Buffer\",\"data\":[");
                for (i, byte) in b.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    let _ = write!(out, "{byte}");
                }
                out.push_str("]}");
            }
            Value::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write(out, item);
                }
                out.push(']');
            }
            Value::Map(entries) => {
                out.push('{');
                let mut first = true;
                for (k, v) in entries {
                    if matches!(v, Value::Ext(10 | 11, _)) {
                        continue; // functions are left out
                    }
                    if !first {
                        out.push(',');
                    }
                    first = false;
                    let key = key_string(k);
                    out.push_str(&serde_json::to_string(&key).unwrap_or_default());
                    out.push(':');
                    write(out, v);
                }
                out.push('}');
            }
        }
    }
    let mut out = String::new();
    write(&mut out, value);
    out
}

/// A map key as the JS object key it becomes.
pub fn key_string(key: &Value) -> String {
    match key {
        Value::String(s) => String::from_utf8_lossy(s.as_bytes()).into_owned(),
        Value::Integer(i) => i.to_string(),
        Value::F64(f) => js_number(*f),
        Value::F32(f) => js_number(f64::from(*f)),
        Value::Boolean(b) => b.to_string(),
        Value::Nil => "null".into(),
        _ => String::new(),
    }
}

/// A number as JavaScript prints it (`String(n)`).
pub fn js_number(f: f64) -> String {
    if f.is_nan() {
        return "NaN".into();
    }
    if f.is_infinite() {
        return if f > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    if f == 0.0 {
        return "0".into();
    }
    let abs = f.abs();
    if (1e-6..1e21).contains(&abs) {
        return format!("{f}");
    }
    // Exponent form: 1e+21, 1.5e-7.
    let s = format!("{f:e}");
    match s.split_once('e') {
        Some((mantissa, exp)) if !exp.starts_with('-') => format!("{mantissa}e+{exp}"),
        _ => s,
    }
}

// --- text queries (sqlstring) ------------------------------------------------------

fn escape_string(out: &mut String, s: &str) {
    out.push('\'');
    for c in s.chars() {
        match c {
            '\0' => out.push_str("\\0"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\u{1a}' => out.push_str("\\Z"),
            '"' => out.push_str("\\\""),
            '\'' => out.push_str("\\'"),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out.push('\'');
}

/// An identifier (`??`): backticks, with `.` separating qualified names.
fn escape_id(out: &mut String, value: &Value) {
    if let Value::Array(items) = value {
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            escape_id(out, item);
        }
        return;
    }
    let text = match value {
        Value::String(s) => String::from_utf8_lossy(s.as_bytes()).into_owned(),
        other => js_string(other),
    };
    out.push('`');
    out.push_str(&text.replace('`', "``").replace('.', "`.`"));
    out.push('`');
}

/// `String(value)` in JS, for the few places sqlstring uses it.
fn js_string(value: &Value) -> String {
    match value {
        Value::Nil => "null".into(),
        Value::Boolean(b) => b.to_string(),
        Value::Integer(i) => i.to_string(),
        Value::F32(f) => js_number(f64::from(*f)),
        Value::F64(f) => js_number(*f),
        Value::String(s) => String::from_utf8_lossy(s.as_bytes()).into_owned(),
        Value::Array(items) => items.iter().map(js_string).collect::<Vec<_>>().join(","),
        _ => "[object Object]".into(),
    }
}

/// One value in a text query, as `SqlString.escape(value)`.
pub fn escape(out: &mut String, value: &Value, stringify_objects: bool) {
    match value {
        Value::Nil => out.push_str("NULL"),
        Value::Boolean(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Integer(i) => {
            let _ = write!(out, "{i}");
        }
        Value::F32(f) => out.push_str(&js_number(f64::from(*f))),
        Value::F64(f) => out.push_str(&js_number(*f)),
        Value::String(s) => escape_string(out, &String::from_utf8_lossy(s.as_bytes())),
        Value::Binary(b) => {
            out.push_str("X'");
            for byte in b {
                let _ = write!(out, "{byte:02x}");
            }
            out.push('\'');
        }
        Value::Array(items) => {
            // arrayToList: nested arrays become groups.
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                if let Value::Array(_) = item {
                    out.push('(');
                    escape(out, item, true);
                    out.push(')');
                } else {
                    escape(out, item, true);
                }
            }
        }
        Value::Map(entries) if !stringify_objects => {
            // objectToValues: `key` = value, functions left out.
            let mut first = true;
            for (k, v) in entries {
                if matches!(v, Value::Ext(10 | 11, _)) {
                    continue;
                }
                if !first {
                    out.push_str(", ");
                }
                first = false;
                escape_id(out, &Value::from(key_string(k)));
                out.push_str(" = ");
                escape(out, v, true);
            }
        }
        Value::Map(_) => escape_string(out, "[object Object]"),
        Value::Ext(..) => out.push_str("NULL"),
    }
}

/// Places `values` in the `?` (value) and `??` (identifier) placeholders of
/// `sql`, as mysql2's `format`. Like sqlstring it does not look at quotes.
pub fn format(sql: &str, values: &[Value]) -> String {
    if values.is_empty() {
        return sql.to_string();
    }
    let bytes = sql.as_bytes();
    let mut out = String::with_capacity(sql.len() + values.len() * 8);
    let mut chunk = 0;
    let mut index = 0;
    let mut i = 0;
    while i < bytes.len() && index < values.len() {
        if bytes[i] != b'?' {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && bytes[i] == b'?' {
            i += 1;
        }
        let run = i - start;
        if run > 2 {
            continue;
        }
        out.push_str(&sql[chunk..start]);
        if run == 2 {
            escape_id(&mut out, &values[index]);
        } else {
            escape(&mut out, &values[index], false);
        }
        chunk = i;
        index += 1;
    }
    if chunk == 0 {
        return sql.to_string();
    }
    out.push_str(&sql[chunk..]);
    out
}

// --- oxmysql argument rules ----------------------------------------------------------

/// `?` not followed by another `?`, as oxmysql counts placeholders.
pub fn count_placeholders(sql: &str) -> usize {
    let b = sql.as_bytes();
    (0..b.len())
        .filter(|&i| b[i] == b'?' && b.get(i + 1) != Some(&b'?'))
        .count()
}

fn map_get<'a>(entries: &'a [(Value, Value)], key: &str) -> Option<&'a Value> {
    entries
        .iter()
        .find(|(k, _)| key_string(k) == key)
        .map(|(_, v)| v)
}

enum Token {
    Index(usize),
    Name(String),
}

/// The parts and tokens of a query with named placeholders, as the
/// named-placeholders package of oxmysql parses it; `None` without any.
fn parse_named(sql: &str) -> Option<(Vec<String>, Vec<Token>)> {
    let b = sql.as_bytes();
    let mut parts = Vec::new();
    let mut tokens = Vec::new();
    let mut in_quote = false;
    let mut escape = false;
    let mut quote = 0u8;
    let mut qcnt = 0;
    let mut start = 0;
    let mut cur = 0;
    let mut last_token_end = 0;

    // The next match of /(?:\?)|(?:(?<!["'])[:@](\d+|[a-zA-Z][a-zA-Z0-9_]*))/ from `from`.
    let next_match = |from: usize| -> Option<(usize, usize, Option<String>)> {
        let mut i = from;
        while i < b.len() {
            let c = b[i];
            if c == b'?' {
                return Some((i, 1, None));
            }
            if (c == b':' || c == b'@') && (i == 0 || (b[i - 1] != b'"' && b[i - 1] != b'\'')) {
                let rest = &b[i + 1..];
                let len = if rest.first().is_some_and(u8::is_ascii_digit) {
                    rest.iter().take_while(|c| c.is_ascii_digit()).count()
                } else if rest.first().is_some_and(u8::is_ascii_alphabetic) {
                    rest.iter()
                        .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
                        .count()
                } else {
                    0
                };
                if len > 0 {
                    return Some((i, len + 1, Some(sql[i + 1..i + 1 + len].to_string())));
                }
            }
            i += 1;
        }
        None
    };

    let mut found = next_match(0);
    found.as_ref()?;
    while let Some((index, len, name)) = found {
        let mut i = cur;
        while i < index {
            let c = b[i];
            if c == b'\\' {
                escape = !escape;
            } else if escape {
                escape = false;
            } else if in_quote && c == quote {
                if b.get(i + 1) == Some(&quote) {
                    i += 1;
                } else {
                    in_quote = false;
                }
            } else if !in_quote && (c == b'"' || c == b'\'') {
                in_quote = true;
                quote = c;
            }
            i += 1;
        }
        if !in_quote {
            parts.push(sql[start..index].to_string());
            tokens.push(match name {
                None => {
                    qcnt += 1;
                    Token::Index(qcnt - 1)
                }
                Some(name) => Token::Name(name),
            });
            start = index + len;
            last_token_end = start;
        }
        cur = index + len;
        found = next_match(index + len);
    }
    if tokens.is_empty() {
        return None;
    }
    if cur < sql.len() {
        parts.push(sql[last_token_end..].to_string());
    }
    Some((parts, tokens))
}

fn trailing_marker(s: &str) -> bool {
    s.ends_with(':') || s.ends_with('@')
}

fn without_marker(s: &str) -> &str {
    if trailing_marker(s) {
        &s[..s.len() - 1]
    } else {
        s
    }
}

/// Converts named placeholders to `?`, taking the values from `params`.
pub fn convert_named(sql: &str, params: &[(Value, Value)]) -> (String, Vec<Value>) {
    let Some((parts, tokens)) = parse_named(sql) else {
        return (sql.to_string(), Vec::new());
    };
    // join(): as the package writes it.
    let mut unnamed = without_marker(&parts[0]).to_string();
    for i in 1..parts.len() {
        if trailing_marker(&parts[i - 1]) {
            unnamed.push('?');
        }
        unnamed.push('?');
        unnamed.push_str(without_marker(&parts[i]));
    }
    if parts.len() == tokens.len() {
        if trailing_marker(parts.last().map_or("", String::as_str)) {
            unnamed.push('?');
        }
        unnamed.push('?');
    }
    // Keys may carry the marker: "@name" and ":name" are "name".
    let normalized: Vec<(String, &Value)> = params
        .iter()
        .map(|(k, v)| {
            let key = key_string(k);
            let key = match key.as_bytes().first() {
                Some(b'@' | b':') => key[1..].to_string(),
                _ => key,
            };
            (key, v)
        })
        .collect();
    let lookup = |key: &str| {
        normalized
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map_or(Value::Nil, |(_, v)| (*v).clone())
    };
    let values = tokens
        .iter()
        .map(|t| match t {
            Token::Index(i) => lookup(&i.to_string()),
            Token::Name(n) => lookup(n),
        })
        .collect();
    (unnamed, values)
}

/// oxmysql's parseArguments: the query and its positional values.
pub fn parse_arguments(
    sql: &str,
    params: &Value,
    named: bool,
) -> Result<(String, Vec<Value>), String> {
    let mut sql = sql.to_string();
    let mut params = params.clone();
    if named {
        if let Value::Map(entries) = &params {
            if sql.contains(':') || sql.contains('@') {
                let (converted, values) = convert_named(&sql, entries);
                sql = converted;
                params = Value::Array(values);
            }
        }
    }
    let placeholders = count_placeholders(&sql);
    let values = match params {
        Value::Array(mut values) => {
            if placeholders > 0 {
                if values.len() < placeholders {
                    values.resize(placeholders, Value::Nil);
                } else if values.len() > placeholders {
                    return Err(format!(
                        "Expected {placeholders} parameters, but received {}.",
                        values.len()
                    ));
                }
            }
            values
        }
        Value::Nil | Value::Ext(10 | 11, _) => Vec::new(),
        Value::Map(entries) => (0..placeholders)
            .map(|i| {
                map_get(&entries, &(i + 1).to_string())
                    .cloned()
                    .unwrap_or(Value::Nil)
            })
            .collect(),
        _ => vec![Value::Nil; placeholders],
    };
    Ok((sql, values))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Value {
        Value::from(v)
    }

    #[test]
    fn escapes_like_sqlstring() {
        let mut out = String::new();
        escape(&mut out, &s("it's \"x\"\n\\"), false);
        assert_eq!(out, r#"'it\'s \"x\"\n\\'"#);
        assert_eq!(format("SELECT ?", &[Value::Nil]), "SELECT NULL");
        assert_eq!(
            format("SELECT ?, ?", &[Value::from(1), Value::from(1.5)]),
            "SELECT 1, 1.5"
        );
        assert_eq!(format("SELECT ??", &[s("a.b")]), "SELECT `a`.`b`");
        assert_eq!(
            format("IN (?)", &[Value::Array(vec![1.into(), 2.into()])]),
            "IN (1, 2)"
        );
        assert_eq!(
            format(
                "VALUES ?",
                &[Value::Array(vec![Value::Array(vec![1.into(), s("a")])])]
            ),
            "VALUES (1, 'a')"
        );
        assert_eq!(
            format(
                "SET ?",
                &[Value::Map(vec![(s("a"), 1.into()), (s("b"), s("x"))])]
            ),
            "SET `a` = 1, `b` = 'x'"
        );
        assert_eq!(format("? ???", &[1.into(), 2.into()]), "1 ???");
        assert_eq!(format("no placeholders", &[1.into()]), "no placeholders");
        assert_eq!(
            format("X ?", &[Value::Binary(vec![0xde, 0xad])]),
            "X X'dead'"
        );
        assert_eq!(format("? ?", &[true.into(), false.into()]), "true false");
    }

    #[test]
    fn js_numbers() {
        assert_eq!(js_number(1.0), "1");
        assert_eq!(js_number(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(js_number(1e21), "1e+21");
        assert_eq!(js_number(1.5e-7), "1.5e-7");
        assert_eq!(js_number(-2.5), "-2.5");
    }

    #[test]
    fn arguments() {
        let (q, v) = parse_arguments("SELECT ? , ?", &Value::Array(vec![1.into()]), true).unwrap();
        assert_eq!((q.as_str(), v.len()), ("SELECT ? , ?", 2));
        assert_eq!(v[1], Value::Nil);
        let e =
            parse_arguments("SELECT ?", &Value::Array(vec![1.into(), 2.into()]), true).unwrap_err();
        assert_eq!(e, "Expected 1 parameters, but received 2.");
        // A table with numbered keys.
        let (_, v) = parse_arguments(
            "SELECT ?, ?",
            &Value::Map(vec![(Value::from(2), s("b")), (Value::from(1), s("a"))]),
            true,
        )
        .unwrap();
        assert_eq!(v, vec![s("a"), s("b")]);
    }

    #[test]
    fn named_placeholders() {
        let params = Value::Map(vec![(s("id"), 5.into()), (s("@name"), s("x"))]);
        let (q, v) = parse_arguments(
            "SELECT * FROM t WHERE id = :id AND name = @name",
            &params,
            true,
        )
        .unwrap();
        assert_eq!(q, "SELECT * FROM t WHERE id = ? AND name = ?");
        assert_eq!(v, vec![5.into(), s("x")]);
        // Inside quotes it is text.
        let (q, v) = parse_arguments("SELECT ':id', :id", &params, true).unwrap();
        assert_eq!(q, "SELECT ':id', ?");
        assert_eq!(v, vec![5.into()]);
        // Unknown names are NULL.
        let (_, v) = parse_arguments("SELECT :nope", &params, true).unwrap();
        assert_eq!(v, vec![Value::Nil]);
        // Disabled: the table is read by position.
        let (q, _) = parse_arguments("SELECT :id", &params, false).unwrap();
        assert_eq!(q, "SELECT :id");
    }
}

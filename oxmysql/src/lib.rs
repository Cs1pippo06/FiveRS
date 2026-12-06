//! A drop-in replacement of oxmysql, written in Rust for FiveRS: the same
//! exports, aliases, events, convars and results, talking to MySQL or
//! MariaDB over the FiveRS TCP API.

mod conn;
mod errors;
mod pool;
mod proto;
mod rows;
mod value;

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::time::Instant;

use fivers::native::{NativeCall, ResultKind};
use fivers::natives::server as natives;
use fivers::{Callback, FuncRef, Result as FResult};
use rmpv::Value;

use crate::conn::{Conn, Opts};
use crate::pool::Pooled;
use crate::rows::{put_array_len, put_js_int, put_map_len, put_nil, put_str, Collect, Res};
use crate::value::{js_number, key_string, parse_arguments, to_json, Param};

const TRIGGER_EVENT_INTERNAL: u64 = 0x91310870;

// --- configuration ---------------------------------------------------------------

#[derive(Clone, Default)]
enum Debug {
    #[default]
    Off,
    All,
    List(Vec<String>),
}

#[derive(Default)]
struct Config {
    named_placeholders: bool,
    slow_query_ms: f64,
    resultset_warning: usize,
    debug: Debug,
    /// `^5[version]`, printed before slow-query warnings.
    db_version: String,
}

thread_local! {
    static CONFIG: RefCell<Config> = RefCell::new(Config {
        named_placeholders: true,
        slow_query_ms: 200.0,
        resultset_warning: 1000,
        ..Config::default()
    });
}

fn convar(name: &str, default: &str) -> String {
    natives::get_convar(name, default).unwrap_or_else(|| default.to_string())
}

fn convar_int(name: &str, default: i32) -> i32 {
    natives::get_convar_int(name, default)
}

/// oxmysql's setDebug, run every second.
fn refresh_config() {
    let slow = convar_int("mysql_slow_query_warning", 200);
    let debug = match convar("mysql_debug", "false").as_str() {
        "false" => Debug::Off,
        text => match serde_json::from_str::<serde_json::Value>(text) {
            Ok(serde_json::Value::Array(items)) => Debug::List(
                items
                    .iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect(),
            ),
            Ok(serde_json::Value::Bool(false)) | Ok(serde_json::Value::Null) => Debug::Off,
            _ => Debug::All,
        },
    };
    CONFIG.with(|c| {
        let mut c = c.borrow_mut();
        c.slow_query_ms = f64::from(slow);
        c.debug = debug;
    });
}

fn split_once(s: &str, sep: char) -> (&str, Option<&str>) {
    match s.find(sep) {
        Some(i) => (&s[..i], Some(&s[i + sep.len_utf8()..])),
        None => (s, None),
    }
}

fn decode_uri_component(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = s
                .get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok());
            if let Some(v) = hex {
                out.push(v);
                i += 3;
                continue;
            }
            return s.to_string();
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

/// Replaces every case-insensitive match of the alias names (followed by
/// `=`) with `to`.
fn replace_aliases(s: &str, aliases: &[&str], to: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    'outer: while i < s.len() {
        for alias in aliases {
            let pat = format!("{alias}=");
            if lower[i..].starts_with(&pat) {
                out.push_str(to);
                i += pat.len();
                continue 'outer;
            }
        }
        let ch = s[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// The options of `mysql_connection_string`, as getConnectionOptions
/// reads them: a `mysql://` URI or `key=value;` pairs with aliases.
fn connection_options(cs: &str) -> Vec<(String, String)> {
    let mut options = Vec::new();
    if cs.contains("mysql://") {
        let rest = cs.split_once("://").map_or(cs, |(_, r)| r);
        let (authority, path_query) = match rest.find(['/', '?', '#']) {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, ""),
        };
        let (userinfo, hostport) = match authority.rfind('@') {
            Some(i) => (Some(&authority[..i]), &authority[i + 1..]),
            None => (None, authority),
        };
        if let Some(userinfo) = userinfo {
            let (user, password) = split_once(userinfo, ':');
            if !user.is_empty() {
                options.push(("user".into(), decode_uri_component(user)));
            }
            if let Some(p) = password.filter(|p| !p.is_empty()) {
                options.push(("password".into(), decode_uri_component(p)));
            }
        }
        let (host, port) = match hostport.rfind(':') {
            Some(i) if hostport[i + 1..].bytes().all(|b| b.is_ascii_digit()) => {
                (&hostport[..i], Some(&hostport[i + 1..]))
            }
            _ => (hostport, None),
        };
        options.push(("host".into(), host.to_string()));
        if let Some(port) = port.filter(|p| !p.is_empty()) {
            options.push(("port".into(), port.to_string()));
        }
        let path_query = path_query.split('#').next().unwrap_or("");
        let (path, query) = split_once(path_query, '?');
        let database = path.trim_start_matches('/');
        if !database.is_empty() {
            options.push(("database".into(), database.to_string()));
        }
        if let Some(query) = query.filter(|q| !q.is_empty()) {
            for parameter in query.split('&') {
                let (k, v) = split_once(parameter, '=');
                options.push((k.to_string(), v.unwrap_or("").to_string()));
            }
        }
    } else {
        let s = replace_aliases(
            cs,
            &[
                "hostname",
                "ip",
                "server",
                "datasource",
                "data source",
                "address",
                "addr",
            ],
            "host=",
        );
        let s = replace_aliases(
            &s,
            &["userid", "user id", "username", "user name", "user", "uid"],
            "user=",
        );
        let s = replace_aliases(&s, &["pwd", "pass"], "password=");
        let s = replace_aliases(&s, &["db"], "database=");
        for parameter in s.split(';') {
            let (k, v) = split_once(parameter, '=');
            if !k.is_empty() {
                options.push((k.to_string(), v.unwrap_or("").to_string()));
            }
        }
    }
    options
}

fn option<'a>(options: &'a [(String, String)], key: &str) -> Option<&'a str> {
    options
        .iter()
        .rev()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn isolation_statement(level: i32) -> &'static str {
    match level {
        1 => "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ",
        3 => "SET TRANSACTION ISOLATION LEVEL READ UNCOMMITTED",
        4 => "SET TRANSACTION ISOLATION LEVEL SERIALIZABLE",
        _ => "SET TRANSACTION ISOLATION LEVEL READ COMMITTED",
    }
}

// --- arguments --------------------------------------------------------------------------------

fn decode_args(raw: &[u8]) -> Vec<Value> {
    match rmpv::decode::read_value(&mut &raw[..]) {
        Ok(Value::Array(items)) => items,
        _ => Vec::new(),
    }
}

fn funcref(v: Option<&Value>) -> Option<FuncRef> {
    match v {
        Some(Value::Ext(10 | 11, bytes)) => Some(FuncRef::from_ref_string(
            String::from_utf8_lossy(bytes).into_owned(),
        )),
        _ => None,
    }
}

fn is_function(v: &Value) -> bool {
    matches!(v, Value::Ext(10 | 11, _))
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Nil) | Some(Value::Boolean(false)) => false,
        Some(Value::Integer(i)) => i.as_i64() != Some(0),
        Some(Value::F64(f)) => *f != 0.0 && !f.is_nan(),
        Some(Value::F32(f)) => *f != 0.0 && !f.is_nan(),
        Some(Value::String(s)) => !s.as_bytes().is_empty(),
        _ => true,
    }
}

/// `typeof` of an argument; `None` is `undefined`.
fn js_typeof(v: Option<&Value>) -> &'static str {
    match v {
        None => "undefined",
        Some(Value::Boolean(_)) => "boolean",
        Some(Value::Integer(_) | Value::F32(_) | Value::F64(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(v) if is_function(v) => "function",
        Some(_) => "object",
    }
}

/// `${value}` in a JS template.
fn js_display(v: &Value) -> String {
    match v {
        Value::Nil => "null".into(),
        Value::Boolean(b) => b.to_string(),
        Value::Integer(i) => i.to_string(),
        Value::F32(f) => js_number(f64::from(*f)),
        Value::F64(f) => js_number(*f),
        Value::String(s) => String::from_utf8_lossy(s.as_bytes()).into_owned(),
        Value::Array(items) => items.iter().map(js_display).collect::<Vec<_>>().join(","),
        _ => "[object Object]".into(),
    }
}

fn invoking_resource(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => String::from_utf8_lossy(s.as_bytes()).into_owned(),
        Some(Value::Nil) | None => natives::get_invoking_resource().unwrap_or_default(),
        Some(other) => js_display(other),
    }
}

/// The result of an async export: the packed value, or the error message.
type Outcome = Result<Vec<u8>, String>;

// --- output, events, callbacks --------------------------------------------------------------------

fn trace(text: &str) {
    println!("{text}");
}

fn console_error(text: &str) {
    trace(&format!("^1Error: {text}^7"));
}

fn console_warn(text: &str) {
    trace(&format!("^3Warning: {text}^7"));
}

/// TriggerEvent with an already encoded object as the single argument.
fn trigger_event(name: &str, object: &[u8]) {
    let mut payload = Vec::with_capacity(object.len() + 1);
    payload.push(0x91);
    payload.extend_from_slice(object);
    let _ = NativeCall::new()
        .str(name)
        .bytes(&payload)
        .int(payload.len() as i64)
        .invoke(TRIGGER_EVENT_INTERNAL, ResultKind::Void);
}

/// The details of an error, as the `err` field of the error events.
fn error_object(out: &mut Vec<u8>, err: &QueryError) {
    match err {
        QueryError::Db(
            conn::Error::Server {
                code,
                state,
                message,
            },
            sql,
        ) => {
            put_map_len(out, 5);
            put_str(out, b"code");
            match errors::name(*code) {
                Some(name) => put_str(out, name.as_bytes()),
                None => put_nil(out),
            }
            put_str(out, b"errno");
            put_js_int(out, i64::from(*code));
            put_str(out, b"sqlState");
            put_str(out, state.as_bytes());
            put_str(out, b"sqlMessage");
            put_str(out, message.as_bytes());
            put_str(out, b"sql");
            put_str(out, sql.as_bytes());
        }
        _ => put_map_len(out, 0),
    }
}

enum QueryError {
    /// A database error, with the SQL that was sent.
    Db(conn::Error, String),
    /// An error of oxmysql itself (arguments, timeouts).
    Message(String),
}

impl QueryError {
    fn message(&self) -> String {
        match self {
            QueryError::Db(e, _) => e.message().to_string(),
            QueryError::Message(m) => m.clone(),
        }
    }
}

/// Calls the callback with a result.
async fn deliver(cb: &FuncRef, value: &[u8], resource: &str) {
    call_back(cb, value, resource);
}

/// Calls the callback of a script with one value.
fn call_back(cb: &FuncRef, value: &[u8], resource: &str) {
    let mut args = Vec::with_capacity(value.len() + 1);
    args.push(0x91);
    args.extend_from_slice(value);
    report_callback_error(cb.call_raw(&args), resource);
}

fn report_callback_error(result: FResult<Vec<u8>>, resource: &str) {
    if let Err(e) = result {
        let e = e.to_string();
        if e.contains("SCRIPT ERROR:") {
            trace(&e);
        } else {
            trace(&format!(
                "^1SCRIPT ERROR in invoking resource {resource}: {e}^0"
            ));
        }
    }
}

/// oxmysql's logError.
fn log_error(
    resource: &str,
    cb: Option<&FuncRef>,
    is_promise: bool,
    err: &QueryError,
    query: Option<&Value>,
    parameters: Option<&Value>,
    include_parameters: bool,
) {
    let message = match err {
        QueryError::Message(m) => strip_script_error(m),
        e => e.message(),
    };
    let mut output = format!("{resource} was unable to execute a query!");
    if let Some(q) = query.filter(|q| truthy(Some(q))) {
        output.push_str(&format!("\nQuery: {}", js_display(q)));
    }
    if include_parameters {
        output.push('\n');
        output.push_str(&parameters.map_or("undefined".into(), to_json));
    }
    output.push('\n');
    output.push_str(&message);

    let mut event = Vec::new();
    put_map_len(&mut event, 5);
    put_str(&mut event, b"query");
    write_value(&mut event, query);
    put_str(&mut event, b"parameters");
    write_value(&mut event, parameters);
    put_str(&mut event, b"message");
    put_str(&mut event, message.as_bytes());
    put_str(&mut event, b"err");
    error_object(&mut event, err);
    put_str(&mut event, b"resource");
    put_str(&mut event, resource.as_bytes());
    trigger_event("oxmysql:error", &event);

    if let (Some(cb), true) = (cb, is_promise) {
        let mut args = Vec::new();
        put_array_len(&mut args, 2);
        put_nil(&mut args);
        put_str(&mut args, output.as_bytes());
        let _ = cb.call_raw(&args);
        return;
    }
    console_error(&output);
}

/// Error text without the `SCRIPT ERROR: citizen:...:N:` prefix.
fn strip_script_error(m: &str) -> String {
    if let Some(start) = m.find("SCRIPT ERROR: citizen:") {
        let rest = &m[start + "SCRIPT ERROR: citizen:".len()..];
        let path_end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '/' || c == '.'))
            .unwrap_or(rest.len());
        let after = &rest[path_end..];
        if let Some(after) = after.strip_prefix(':') {
            let digits = after.bytes().take_while(u8::is_ascii_digit).count();
            if digits > 0 {
                let tail = after[digits..].trim_start_matches([':', ' ', '\t', '\n', '\r']);
                return format!("{}{}", &m[..start], tail);
            }
        }
    }
    m.to_string()
}

fn write_value(out: &mut Vec<u8>, v: Option<&Value>) {
    match v {
        Some(v) => {
            let _ = rmpv::encode::write_value(out, v);
        }
        None => put_nil(out),
    }
}

/// Whether `mysql_debug` covers the resource.
fn debug_for(resource: &str) -> bool {
    CONFIG.with(|c| match &c.borrow().debug {
        Debug::Off => false,
        Debug::All => true,
        Debug::List(names) => names.iter().any(|n| n == resource),
    })
}

/// oxmysql's logQuery.
fn log_query(resource: &str, query: &str, ms: f64, parameters: Option<&[Value]>) {
    let (slow, version) = CONFIG.with(|c| {
        let c = c.borrow();
        (c.slow_query_ms, c.db_version.clone())
    });
    if ms >= slow || debug_for(resource) {
        let params = parameters
            .map(|p| format!(" {}", to_json(&Value::Array(p.to_vec()))))
            .unwrap_or_default();
        trace(&format!(
            "{version} ^3{resource} took {ms:.4}ms to execute a query!\n{query}{params}^0"
        ));
    }
}

// --- the profiler of mysql_debug ----------------------------------------------------

thread_local! {
    /// Whether the server supports query profiling; unknown at first.
    static PROFILER: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

const PROFILER_STATEMENTS: [&str; 4] = [
    "SET profiling_history_size = 0",
    "SET profiling = 0",
    "SET profiling_history_size = 100",
    "SET profiling = 1",
];

/// runProfiler: turns profiling on for the queries of a debugged resource,
/// so their times come from the server. False when the times come from
/// the clock instead.
async fn run_profiler(conn: &mut Conn, resource: &str) -> bool {
    if !debug_for(resource) || PROFILER.with(|p| p.get()) == Some(false) {
        return false;
    }
    for statement in PROFILER_STATEMENTS {
        if let Err(e) = conn.exec(statement).await {
            if PROFILER.with(|p| p.get()).is_none() {
                console_warn(&format!(
                    "^3Query profiling is unavailable on this database server ({}). Falling back to basic query timing.^0",
                    e.message()
                ));
            }
            PROFILER.with(|p| p.set(Some(false)));
            return false;
        }
    }
    PROFILER.with(|p| p.set(Some(true)));
    true
}

/// `parseFloat` of JavaScript: the number at the start of the text.
fn js_parse_float(text: &str) -> f64 {
    let t = text.trim_start();
    let b = t.as_bytes();
    let mut end = 0;
    if matches!(b.first(), Some(b'+' | b'-')) {
        end = 1;
    }
    let digits = |from: usize| from + b[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    end = digits(end);
    if b.get(end) == Some(&b'.') {
        end = digits(end + 1);
    }
    if matches!(b.get(end), Some(b'e' | b'E')) {
        let mut e = end + 1;
        if matches!(b.get(e), Some(b'+' | b'-')) {
            e += 1;
        }
        let after = digits(e);
        if after > e {
            end = after;
        }
    }
    t[..end].parse().unwrap_or(f64::NAN)
}

/// The durations in milliseconds the server measured for the profiled
/// queries: their total, or one per query with `per_query`. None if the
/// server cannot give them.
async fn profiled(conn: &mut Conn, per_query: bool) -> Option<Vec<f64>> {
    let sql = if per_query {
        "SELECT FORMAT(SUM(DURATION) * 1000, 4) AS `duration` FROM INFORMATION_SCHEMA.PROFILING GROUP BY QUERY_ID"
    } else {
        "SELECT FORMAT(SUM(DURATION) * 1000, 4) AS `duration` FROM INFORMATION_SCHEMA.PROFILING"
    };
    let mut sink = Collect::default();
    if conn.query(sql, &mut sink).await.is_err() {
        PROFILER.with(|p| p.set(Some(false)));
        return None;
    }
    let res = sink.results.first()?;
    let durations = (0..res.row_count())
        .filter_map(|i| res.row(i))
        .filter_map(|row| rmpv::decode::read_value(&mut &row[..]).ok())
        .map(|row| match map_get(&row, "duration") {
            Some(Value::String(s)) => js_parse_float(s.as_str().unwrap_or("")),
            _ => f64::NAN,
        })
        .collect();
    Some(durations)
}

/// profileBatchStatements: logs the profiled queries of a batch, from
/// `offset`, and starts profiling the next ones.
async fn profile_batch(
    conn: &mut Conn,
    resource: &str,
    queries: &[(&str, &[Value])],
    offset: usize,
) {
    let Some(durations) = profiled(conn, true).await else {
        return;
    };
    for statement in PROFILER_STATEMENTS {
        if conn.exec(statement).await.is_err() {
            PROFILER.with(|p| p.set(Some(false)));
            return;
        }
    }
    for (i, ms) in durations.into_iter().enumerate() {
        let Some((sql, values)) = queries.get(offset + i) else {
            break;
        };
        log_query(resource, sql, ms, Some(values));
    }
}

fn validate_result_set(resource: &str, query: &str, rows: usize) {
    let limit = CONFIG.with(|c| c.borrow().resultset_warning);
    if rows >= limit {
        console_warn(&format!(
            "{resource} executed a query with an oversized result set ({rows} results)!\n{query}"
        ));
    }
}

// --- queries ------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    All,
    Single,
    Scalar,
    Update,
    Insert,
}

async fn connection() -> Result<Pooled, QueryError> {
    while !pool::is_ready() {
        fivers::next_tick().await;
    }
    pool::get()
        .await
        .map_err(|e| QueryError::Db(e, String::new()))
}

/// Runs a text query with its values placed in it, as mysql2's `query`.
async fn text_query(conn: &mut Conn, sql: &str, values: &[Value]) -> Result<Vec<Res>, QueryError> {
    let formatted = value::format(sql, values);
    let mut sink = Collect::default();
    match conn.query(&formatted, &mut sink).await {
        Ok(()) => Ok(sink.results),
        Err(e) => Err(QueryError::Db(e, formatted)),
    }
}

fn row_total(results: &[Res]) -> usize {
    match results {
        [one] => one.row_count(),
        many => many.len(),
    }
}

/// parseResponse for the results of one command.
fn write_response(out: &mut Vec<u8>, kind: Kind, results: &[Res]) {
    match results {
        [] => put_nil(out),
        [res] => match (kind, res) {
            (Kind::All, res) => res.write(out),
            (Kind::Insert, Res::Ok(ok)) => put_js_int(out, ok.insert_id as i64),
            (Kind::Update, Res::Ok(ok)) => put_js_int(out, ok.affected_rows as i64),
            (Kind::Single, res @ Res::Rows { .. }) => match res.row(0) {
                Some(row) => out.extend_from_slice(row),
                None => put_nil(out),
            },
            (
                Kind::Scalar,
                Res::Rows {
                    data,
                    first_value: Some((s, e)),
                    ..
                },
            ) => out.extend_from_slice(&data[*s..*e]),
            _ => put_nil(out),
        },
        many => match kind {
            Kind::All => {
                put_array_len(out, many.len());
                for res in many {
                    res.write(out);
                }
            }
            Kind::Single => many[0].write(out),
            Kind::Scalar => match &many[0] {
                Res::Rows { .. } => match many[0].row(0) {
                    Some(row) => out.extend_from_slice(row),
                    None => put_nil(out),
                },
                Res::Ok(_) => put_js_int(out, 0),
            },
            Kind::Insert | Kind::Update => put_nil(out),
        },
    }
}

struct Call {
    resource: String,
    cb: Option<FuncRef>,
    is_promise: bool,
}

/// oxmysql's rawQuery.
async fn raw_query(kind: Kind, call: Call, query: Option<Value>, parameters: Option<Value>) {
    let named = CONFIG.with(|c| c.borrow().named_placeholders);
    let Call {
        resource,
        cb,
        is_promise,
    } = call;
    let (sql, values) = match &query {
        Some(Value::String(s)) if s.as_str().is_some() => {
            let params = parameters.clone().unwrap_or(Value::Nil);
            match parse_arguments(s.as_str().unwrap_or(""), &params, named) {
                Ok(parsed) => parsed,
                Err(m) => {
                    let err = QueryError::Message(m);
                    return log_error(
                        &resource,
                        cb.as_ref(),
                        is_promise,
                        &err,
                        query.as_ref(),
                        parameters.as_ref(),
                        false,
                    );
                }
            }
        }
        other => {
            let err = QueryError::Message(format!(
                "Expected query to be a string but received {} instead.",
                js_typeof(other.as_ref())
            ));
            return log_error(
                &resource,
                cb.as_ref(),
                is_promise,
                &err,
                query.as_ref(),
                parameters.as_ref(),
                false,
            );
        }
    };
    let mut conn = match connection().await {
        Ok(c) => c,
        Err(err) => {
            let q = Value::from(sql.as_str());
            let p = Value::Array(values);
            return log_error(
                &resource,
                cb.as_ref(),
                is_promise,
                &err,
                Some(&q),
                Some(&p),
                false,
            );
        }
    };
    let has_profiler = run_profiler(&mut conn, &resource).await;
    let start = Instant::now();
    let result = text_query(&mut conn, &sql, &values).await;
    if result.is_ok() && has_profiler {
        if let Some(&ms) = profiled(&mut conn, false)
            .await
            .as_ref()
            .and_then(|d| d.first())
        {
            log_query(&resource, &sql, ms, Some(&values));
        }
    }
    drop(conn);
    match result {
        Ok(results) => {
            if !has_profiler {
                log_query(
                    &resource,
                    &sql,
                    start.elapsed().as_secs_f64() * 1000.0,
                    Some(&values),
                );
            }
            validate_result_set(&resource, &sql, row_total(&results));
            if let Some(cb) = &cb {
                let mut out = Vec::new();
                write_response(&mut out, kind, &results);
                drop(results);
                deliver(cb, &out, &resource).await;
            }
        }
        Err(err) => {
            let q = Value::from(sql.as_str());
            let p = Value::Array(values);
            log_error(
                &resource,
                cb.as_ref(),
                is_promise,
                &err,
                Some(&q),
                Some(&p),
                true,
            );
        }
    }
}

/// executeType: the kind of a prepared statement from its first word.
fn execute_kind(sql: &str) -> Kind {
    let trimmed = sql.trim_start();
    let word: String = trimmed
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if word.is_empty() || !trimmed[word.len()..].starts_with(char::is_whitespace) {
        return Kind::All;
    }
    match word.to_ascii_uppercase().as_str() {
        "INSERT" => Kind::Insert,
        "UPDATE" | "DELETE" => Kind::Update,
        _ => Kind::All,
    }
}

/// An array of a parameter table: numbered keys of a map are 1-based.
fn numbered(entries: &[(Value, Value)]) -> Vec<Option<Value>> {
    let mut arr: Vec<Option<Value>> = Vec::new();
    for (k, v) in entries {
        let key = key_string(k);
        let digits: String = key
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '-')
            .collect();
        if let Ok(n) = digits.parse::<i64>() {
            if (1..1 << 24).contains(&n) {
                let i = (n - 1) as usize;
                if arr.len() <= i {
                    arr.resize(i + 1, None);
                }
                arr[i] = Some(v.clone());
            }
        }
    }
    arr
}

/// parseExecute: the parameter sets of a prepared statement.
fn parse_execute(placeholders: usize, parameters: Option<&Value>) -> Vec<Option<Vec<Value>>> {
    let list: Vec<Option<Value>> = match parameters {
        Some(Value::Array(items)) => items.iter().cloned().map(Some).collect(),
        Some(Value::Map(entries)) => numbered(entries),
        _ => return Vec::new(),
    };
    let present = || list.iter().flatten();
    if present().all(|v| matches!(v, Value::Array(_))) {
        return list
            .into_iter()
            .map(|v| match v {
                Some(Value::Array(items)) => Some(items),
                _ => None,
            })
            .collect();
    }
    let is_object = |v: &Value| {
        matches!(
            v,
            Value::Array(_) | Value::Map(_) | Value::Nil | Value::Binary(_)
        )
    };
    if present().all(is_object) {
        return list
            .into_iter()
            .map(|v| match v {
                Some(Value::Array(items)) => Some(items),
                Some(Value::Map(entries)) => {
                    let mut values: Vec<Value> = numbered(&entries)
                        .into_iter()
                        .map(|v| v.unwrap_or(Value::Nil))
                        .collect();
                    if values.len() < placeholders {
                        values.resize(placeholders, Value::Nil);
                    }
                    Some(values)
                }
                _ => None,
            })
            .collect();
    }
    vec![Some(
        list.into_iter().map(|v| v.unwrap_or(Value::Nil)).collect(),
    )]
}

/// One item of rawExecute's response, with what the unpacked form needs.
struct Item {
    bytes: Vec<u8>,
    /// For a result of exactly one row: the row, its key count and its
    /// first value.
    single_row: Option<(Vec<u8>, usize, Vec<u8>)>,
}

/// oxmysql's rawExecute (the `prepare` and `rawExecute` exports).
async fn raw_execute(call: Call, query: Option<Value>, parameters: Option<Value>, unpack: bool) {
    let Call {
        resource,
        cb,
        is_promise,
    } = call;
    let sql = match &query {
        Some(Value::String(s)) if s.as_str().is_some() => s.as_str().unwrap_or("").to_string(),
        other => {
            let err = QueryError::Message(format!(
                "Expected query to be a string but received {} instead.",
                js_typeof(other.as_ref())
            ));
            return log_error(
                &resource,
                cb.as_ref(),
                is_promise,
                &err,
                query.as_ref(),
                parameters.as_ref(),
                false,
            );
        }
    };
    let kind = execute_kind(&sql);
    let placeholders = sql.matches('?').count();
    let sets = parse_execute(
        placeholders,
        parameters.as_ref().filter(|p| !is_function(p)),
    );
    let parsed_parameters = || {
        Value::Array(
            sets.iter()
                .map(|s| s.as_ref().map_or(Value::Nil, |v| Value::Array(v.clone())))
                .collect(),
        )
    };

    let mut conn = match connection().await {
        Ok(c) => c,
        Err(err) => {
            let p = parsed_parameters();
            return log_error(
                &resource,
                cb.as_ref(),
                is_promise,
                &err,
                query.as_ref(),
                Some(&p),
                false,
            );
        }
    };

    let has_profiler = run_profiler(&mut conn, &resource).await;
    let count = sets.len().max(1);
    let mut items: Vec<Item> = Vec::new();
    // The values of each set as sent, for the profiler's log.
    let mut sent: Vec<Vec<Value>> = Vec::with_capacity(count);
    for index in 0..count {
        let mut values: Vec<Value> = sets.get(index).cloned().flatten().unwrap_or_default();
        if !values.is_empty() && placeholders > values.len() {
            values.resize(placeholders, Value::Nil);
        }
        sent.push(values.clone());
        let params: Vec<Param> = values.iter().map(Param::from_value).collect();
        let start = Instant::now();
        let mut sink = Collect::default();
        let result = async {
            let stmt = conn.prepare(&sql).await?;
            conn.execute(&stmt, &params, &mut sink).await
        }
        .await;
        if let Err(e) = result {
            drop(conn);
            let p = parsed_parameters();
            let err = QueryError::Db(e, sql.clone());
            return log_error(
                &resource,
                cb.as_ref(),
                is_promise,
                &err,
                query.as_ref(),
                Some(&p),
                false,
            );
        }
        let results = sink.results;
        let push = |items: &mut Vec<Item>, res: &Res| {
            let mut bytes = Vec::new();
            if unpack {
                write_response(&mut bytes, kind, std::slice::from_ref(res));
            } else {
                res.write(&mut bytes);
            }
            let single_row = match res {
                Res::Rows {
                    data,
                    starts,
                    first_value,
                    keys,
                } if starts.len() == 1 => Some((
                    data.clone(),
                    *keys,
                    first_value
                        .map(|(s, e)| data[s..e].to_vec())
                        .unwrap_or_default(),
                )),
                _ => None,
            };
            items.push(Item { bytes, single_row });
        };
        if results.len() > 1 {
            for res in &results {
                push(&mut items, res);
            }
        } else if let Some(res @ Res::Rows { .. }) = results.first().filter(|r| r.row_count() > 1) {
            // Each row of a result with several rows is an item.
            for i in 0..res.row_count() {
                let row = res.row(i).unwrap_or_default().to_vec();
                let bytes = if unpack && kind != Kind::All {
                    vec![0xC0]
                } else {
                    row
                };
                items.push(Item {
                    bytes,
                    single_row: None,
                });
            }
        } else if let Some(res) = results.first() {
            push(&mut items, res);
        }
        if has_profiler && ((index > 0 && index % 100 == 0) || index == count - 1) {
            let queries: Vec<(&str, &[Value])> =
                sent.iter().map(|v| (sql.as_str(), v.as_slice())).collect();
            profile_batch(
                &mut conn,
                &resource,
                &queries,
                if index < 100 { 0 } else { index },
            )
            .await;
        } else if !has_profiler {
            log_query(
                &resource,
                &sql,
                start.elapsed().as_secs_f64() * 1000.0,
                Some(&values),
            );
        }
        validate_result_set(&resource, &sql, row_total(&results));
    }
    drop(conn);

    let Some(cb) = cb else { return };
    let mut out = Vec::new();
    if items.len() == 1 {
        let item = &items[0];
        if unpack && kind == Kind::All {
            match &item.single_row {
                Some((_, 1, first)) => out.extend_from_slice(first),
                Some((row, _, _)) => out.extend_from_slice(row),
                None => put_nil(&mut out),
            }
        } else {
            out.extend_from_slice(&item.bytes);
        }
    } else {
        put_array_len(&mut out, items.len());
        for item in &items {
            out.extend_from_slice(&item.bytes);
        }
    }
    drop(items);
    deliver(&cb, &out, &resource).await;
}

struct TxQuery {
    sql: String,
    values: Vec<Value>,
}

fn map_get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Map(entries) => entries
            .iter()
            .find(|(k, _)| key_string(k) == key)
            .map(|(_, v)| v),
        _ => None,
    }
}

/// parseTransaction.
fn parse_transaction(
    queries: Option<&Value>,
    parameters: Option<&Value>,
) -> Result<Vec<TxQuery>, String> {
    let named = CONFIG.with(|c| c.borrow().named_placeholders);
    let Some(Value::Array(list)) = queries else {
        return Err(format!(
            "Transaction queries must be array, received '{}'.",
            js_typeof(queries)
        ));
    };
    let parameters = match parameters {
        Some(p) if truthy(Some(p)) && !is_function(p) => p.clone(),
        _ => Value::Array(Vec::new()),
    };
    let parse = |q: Option<&Value>, p: &Value| -> Result<TxQuery, String> {
        match q {
            Some(Value::String(s)) if s.as_str().is_some() => {
                let (sql, values) = parse_arguments(s.as_str().unwrap_or(""), p, named)?;
                Ok(TxQuery { sql, values })
            }
            other => Err(format!(
                "Expected query to be a string but received {} instead.",
                js_typeof(other)
            )),
        }
    };
    if let Some(Value::Array(_)) = list.first() {
        return list
            .iter()
            .map(|q| {
                let Value::Array(pair) = q else {
                    return parse(Some(q), &Value::Nil);
                };
                match pair.get(1) {
                    Some(p @ (Value::Array(_) | Value::Map(_) | Value::Nil)) => {
                        parse(pair.first(), p)
                    }
                    other => Err(format!(
                        "Transaction parameters must be array or object, received '{}'.",
                        js_typeof(other)
                    )),
                }
            })
            .collect();
    }
    list.iter()
        .map(|q| match map_get(q, "query") {
            Some(sql) => {
                let p = map_get(q, "parameters")
                    .filter(|v| truthy(Some(v)))
                    .or_else(|| map_get(q, "values"))
                    .cloned()
                    .unwrap_or(Value::Nil);
                parse(Some(sql), &p)
            }
            None => parse(Some(q), &parameters),
        })
        .collect()
}

/// oxmysql's rawTransaction.
async fn raw_transaction(call: Call, queries: Option<Value>, parameters: Option<Value>) {
    let Call {
        resource,
        cb,
        is_promise,
    } = call;
    let transactions = match parse_transaction(queries.as_ref(), parameters.as_ref()) {
        Ok(t) => t,
        Err(m) => {
            return log_error(
                &resource,
                cb.as_ref(),
                is_promise,
                &QueryError::Message(m),
                None,
                None,
                false,
            )
        }
    };
    let mut conn = match connection().await {
        Ok(c) => c,
        Err(err) => return log_error(&resource, cb.as_ref(), is_promise, &err, None, None, false),
    };
    let mut response = false;
    let has_profiler = run_profiler(&mut conn, &resource).await;
    let run = async {
        conn.exec("START TRANSACTION")
            .await
            .map_err(|e| QueryError::Db(e, "START TRANSACTION".into()))?;
        let count = transactions.len();
        for (i, t) in transactions.iter().enumerate() {
            let start = Instant::now();
            text_query(&mut conn, &t.sql, &t.values).await?;
            if has_profiler && ((i > 0 && i % 100 == 0) || i == count - 1) {
                let queries: Vec<(&str, &[Value])> = transactions
                    .iter()
                    .map(|t| (t.sql.as_str(), t.values.as_slice()))
                    .collect();
                profile_batch(&mut conn, &resource, &queries, if i < 100 { 0 } else { i }).await;
            } else if !has_profiler {
                log_query(
                    &resource,
                    &t.sql,
                    start.elapsed().as_secs_f64() * 1000.0,
                    Some(&t.values),
                );
            }
        }
        conn.exec("COMMIT")
            .await
            .map_err(|e| QueryError::Db(e, "COMMIT".into()))
    };
    match run.await {
        Ok(()) => response = true,
        Err(err) => {
            let _ = conn.exec("ROLLBACK").await;
            let detail = match &err {
                QueryError::Db(_, sql) if !sql.is_empty() => sql.clone(),
                _ => {
                    let lines: Vec<String> = transactions
                        .iter()
                        .map(|t| format!("{} {}", t.sql, to_json(&Value::Array(t.values.clone()))))
                        .collect();
                    format!(
                        "{}\n{}",
                        lines.join("\n"),
                        parameters.as_ref().map_or("undefined".into(), to_json)
                    )
                }
            };
            let message = err.message();
            console_error(&format!(
                "{resource} was unable to complete a transaction!\n{detail}\n{message}"
            ));
            let mut event = Vec::new();
            put_map_len(&mut event, 5);
            put_str(&mut event, b"query");
            put_str(&mut event, detail.as_bytes());
            put_str(&mut event, b"parameters");
            write_value(&mut event, parameters.as_ref());
            put_str(&mut event, b"message");
            put_str(&mut event, message.as_bytes());
            put_str(&mut event, b"err");
            error_object(&mut event, &err);
            put_str(&mut event, b"resource");
            put_str(&mut event, resource.as_bytes());
            trigger_event("oxmysql:transaction-error", &event);
        }
    }
    drop(conn);
    if let Some(cb) = &cb {
        call_back(cb, &[if response { 0xC3 } else { 0xC2 }], &resource);
    }
}

/// oxmysql's startTransaction: the script's function receives a query
/// function and runs its queries on one connection; returning false rolls
/// them back.
async fn start_transaction(resource: String, queries: Option<FuncRef>) -> bool {
    let Some(queries) = queries else { return false };
    let Ok(conn) = connection().await else {
        return false;
    };
    let slot: Rc<RefCell<Option<Pooled>>> = Rc::new(RefCell::new(Some(conn)));
    let closed = Rc::new(std::cell::Cell::new(false));

    let timer = {
        let closed = closed.clone();
        fivers::set_timeout(30_000, move || closed.set(true))
    };

    let query_fn = {
        let slot = slot.clone();
        let closed = closed.clone();
        Callback::raw(move |raw: &[u8]| {
            let args = decode_args(raw);
            let slot = slot.clone();
            let closed = closed.clone();
            let named = CONFIG.with(|c| c.borrow().named_placeholders);
            let task = async move {
                let sql_value = args.first().cloned();
                let params = args.get(1).cloned().unwrap_or(Value::Nil);
                let Some(Value::String(s)) = &sql_value else {
                    return Err(format!(
                        "Expected query to be a string but received {} instead.",
                        js_typeof(sql_value.as_ref())
                    ));
                };
                let (sql, values) = parse_arguments(s.as_str().unwrap_or(""), &params, named)?;
                let fail = |m: &str| {
                    format!(
                        "Query: {sql}\n{}\n{m}",
                        to_json(&Value::Array(values.clone()))
                    )
                };
                if closed.get() {
                    return Err(fail(
                        "Connection used by transaction timed out after 30 seconds.",
                    ));
                }
                let Some(mut conn) = slot.borrow_mut().take() else {
                    return Err(fail("the transaction is already running a query"));
                };
                let result = text_query(&mut conn, &sql, &values).await;
                *slot.borrow_mut() = Some(conn);
                match result {
                    Ok(results) => {
                        let mut out = vec![0x91];
                        write_response(&mut out, Kind::All, &results);
                        Ok(out)
                    }
                    Err(e) => Err(fail(&e.message())),
                }
            };
            async_retval(task)
        })
    };

    let begin = {
        let mut guard = slot.borrow_mut().take();
        let r = match guard.as_mut() {
            Some(c) => c
                .exec("START TRANSACTION")
                .await
                .map_err(|e| e.message().to_string()),
            None => Err("no connection".into()),
        };
        *slot.borrow_mut() = guard;
        r
    };

    let outcome: Result<bool, String> = match begin {
        Err(m) => Err(m),
        Ok(()) => match queries.call_async::<_, Value>(&(query_fn.clone(),)).await {
            Err(e) => Err(e.to_string()),
            Ok(_) if closed.get() => Err("Transaction has timed out after 30 seconds.".into()),
            Ok(commit) => Ok(!matches!(commit, Value::Boolean(false))),
        },
    };
    timer.abort();
    closed.set(true);

    let mut conn = slot.borrow_mut().take();
    let response = match (outcome, conn.as_mut()) {
        (Ok(true), Some(c)) => c.exec("COMMIT").await.is_ok(),
        (Ok(false), Some(c)) => {
            let _ = c.exec("ROLLBACK").await;
            false
        }
        (Err(m), c) => {
            if let Some(c) = c {
                let _ = c.exec("ROLLBACK").await;
            }
            log_error(
                &resource,
                None,
                true,
                &QueryError::Message(m),
                None,
                None,
                false,
            );
            false
        }
        (_, None) => false,
    };
    drop(conn);
    response
}

/// The result of a call that answers later: the `__cfx_async_retval`
/// object, whose function receives `([value])` or `(nil, message)`.
fn async_retval<F>(task: F) -> Result<Vec<u8>, String>
where
    F: Future<Output = Result<Vec<u8>, String>> + 'static,
{
    let handle = fivers::spawn_now(task);
    let slot = Rc::new(RefCell::new(Some(handle)));
    let setter = Callback::new(move |reply: FuncRef| {
        let Some(handle) = slot.borrow_mut().take() else {
            return;
        };
        fivers::spawn_now(async move {
            let mut args = Vec::new();
            match handle.await {
                Some(Ok(results)) => {
                    // `results` is the array of the returned values.
                    put_array_len(&mut args, 1);
                    args.extend_from_slice(&results);
                }
                Some(Err(message)) => {
                    put_array_len(&mut args, 2);
                    put_nil(&mut args);
                    put_str(&mut args, message.as_bytes());
                }
                None => {
                    put_array_len(&mut args, 2);
                    put_nil(&mut args);
                    put_str(&mut args, b"the task was aborted");
                }
            }
            let _ = reply.call_raw(&args);
        });
    });
    let mut out = vec![0x91];
    put_map_len(&mut out, 1);
    put_str(&mut out, b"__cfx_async_retval");
    out.extend_from_slice(&fivers::msgpack::pack(&setter).map_err(|e| e.to_string())?);
    Ok(out)
}

// --- exports --------------------------------------------------------------------------------------------

type Exported = Rc<dyn Fn(&[u8]) -> Result<Vec<u8>, String>>;

/// Answers the export event `event` with a raw callback.
fn provide_event(event: String, func: Exported) {
    let handler = fivers::events::on(&event, move |set_cb: FuncRef| -> FResult<()> {
        let func = func.clone();
        let callback = Callback::raw(move |args: &[u8]| func(args));
        let result = set_cb.invoke(&(callback.clone(),));
        callback.release_if_unused();
        result
    });
    std::mem::forget(handler);
}

/// The query exports: `(query, parameters, cb, invokingResource, isPromise)`.
fn query_export(kind: Option<Kind>) -> Exported {
    Rc::new(move |raw: &[u8]| {
        let mut args = decode_args(raw).into_iter();
        let query = args.next();
        let parameters = args.next();
        let cb_arg = args.next();
        let resource = invoking_resource(args.next().as_ref());
        let is_promise = truthy(args.next().as_ref());
        let cb = funcref(cb_arg.as_ref()).or_else(|| funcref(parameters.as_ref()));
        let call = Call {
            resource,
            cb,
            is_promise,
        };
        match kind {
            Some(kind) => fivers::spawn_now(raw_query(kind, call, query, parameters)),
            None => fivers::spawn_now(raw_execute(call, query, parameters, false)),
        };
        Ok(vec![0x90])
    })
}

fn prepare_export() -> Exported {
    Rc::new(|raw: &[u8]| {
        let mut args = decode_args(raw).into_iter();
        let query = args.next();
        let parameters = args.next();
        let cb_arg = args.next();
        let resource = invoking_resource(args.next().as_ref());
        let is_promise = truthy(args.next().as_ref());
        let cb = funcref(cb_arg.as_ref()).or_else(|| funcref(parameters.as_ref()));
        fivers::spawn_now(raw_execute(
            Call {
                resource,
                cb,
                is_promise,
            },
            query,
            parameters,
            true,
        ));
        Ok(vec![0x90])
    })
}

fn transaction_export() -> Exported {
    Rc::new(|raw: &[u8]| {
        let mut args = decode_args(raw).into_iter();
        let queries = args.next();
        let parameters = args.next();
        let cb_arg = args.next();
        let resource = invoking_resource(args.next().as_ref());
        let is_promise = truthy(args.next().as_ref());
        let cb = funcref(cb_arg.as_ref()).or_else(|| funcref(parameters.as_ref()));
        fivers::spawn_now(raw_transaction(
            Call {
                resource,
                cb,
                is_promise,
            },
            queries,
            parameters,
        ));
        Ok(vec![0x90])
    })
}

/// The `_async` and `Sync` form of an export: `(query, parameters,
/// invokingResource)`, answered when the callback is called.
fn async_export(exp: Exported) -> Exported {
    Rc::new(move |raw: &[u8]| {
        let mut args = decode_args(raw).into_iter();
        let query = args.next().unwrap_or(Value::Nil);
        let parameters = args.next().unwrap_or_else(|| Value::Array(Vec::new()));
        let resource = args
            .next()
            .unwrap_or_else(|| Value::from(natives::get_invoking_resource().unwrap_or_default()));

        let result: Rc<RefCell<Option<Outcome>>> = Rc::new(RefCell::new(None));
        let waker: Rc<RefCell<Option<std::task::Waker>>> = Rc::new(RefCell::new(None));
        let resolve = {
            let result = result.clone();
            let waker = waker.clone();
            Callback::raw(move |raw: &[u8]| {
                let mut args = decode_args(raw).into_iter();
                let value = args.next().unwrap_or(Value::Nil);
                let err = args.next();
                let outcome = if truthy(err.as_ref()) {
                    Err(err.map(|e| js_display(&e)).unwrap_or_default())
                } else {
                    // The results of the call: one value.
                    let mut out = vec![0x91];
                    let _ = rmpv::encode::write_value(&mut out, &value);
                    Ok(out)
                };
                *result.borrow_mut() = Some(outcome);
                if let Some(w) = waker.borrow_mut().take() {
                    w.wake();
                }
                Ok(vec![0x90])
            })
        };
        let mut call = Vec::new();
        put_array_len(&mut call, 5);
        let _ = rmpv::encode::write_value(&mut call, &query);
        let _ = rmpv::encode::write_value(&mut call, &parameters);
        call.extend_from_slice(&fivers::msgpack::pack(&resolve).map_err(|e| e.to_string())?);
        let _ = rmpv::encode::write_value(&mut call, &resource);
        call.push(0xC3);
        // The export reads the callback as a reference: it must be taken
        // like one, as when another runtime passes it.
        exp(&call)?;

        let task = std::future::poll_fn(move |cx| {
            let _keep = &resolve;
            match result.borrow_mut().take() {
                Some(r) => std::task::Poll::Ready(r),
                None => {
                    *waker.borrow_mut() = Some(cx.waker().clone());
                    std::task::Poll::Pending
                }
            }
        });
        async_retval(task)
    })
}

fn register(name: &str, exp: Exported) {
    let resource = natives::get_current_resource_name().unwrap_or_else(|| "oxmysql".into());
    provide_event(format!("__cfx_export_{resource}_{name}"), exp.clone());
    let async_exp = async_export(exp.clone());
    provide_event(
        format!("__cfx_export_{resource}_{name}_async"),
        async_exp.clone(),
    );
    provide_event(
        format!("__cfx_export_{resource}_{name}Sync"),
        async_exp.clone(),
    );

    let ghmattimysql = match name {
        "query" => Some("execute"),
        "scalar" => Some("scalar"),
        "transaction" => Some("transaction"),
        "store" => Some("store"),
        _ => None,
    };
    if let Some(alias) = ghmattimysql {
        provide_event(format!("__cfx_export_ghmattimysql_{alias}"), exp.clone());
        provide_event(format!("__cfx_export_ghmattimysql_{alias}Sync"), async_exp);
    }
    let mysql_async = match name {
        "update" => Some("mysql_execute"),
        "insert" => Some("mysql_insert"),
        "query" => Some("mysql_fetch_all"),
        "scalar" => Some("mysql_fetch_scalar"),
        "transaction" => Some("mysql_transaction"),
        "store" => Some("mysql_store"),
        _ => None,
    };
    if let Some(alias) = mysql_async {
        provide_event(format!("__cfx_export_mysql-async_{alias}"), exp);
    }
}

fn register_exports() {
    register(
        "isReady",
        Rc::new(|_| {
            let mut out = vec![0x91];
            rows::put_bool(&mut out, pool::is_ready());
            Ok(out)
        }),
    );
    register(
        "awaitConnection",
        Rc::new(|_| {
            async_retval(async {
                while !pool::is_ready() {
                    fivers::next_tick().await;
                }
                Ok(vec![0x91, 0xC3])
            })
        }),
    );
    register("query", query_export(Some(Kind::All)));
    register("single", query_export(Some(Kind::Single)));
    register("scalar", query_export(Some(Kind::Scalar)));
    register("update", query_export(Some(Kind::Update)));
    register("insert", query_export(Some(Kind::Insert)));
    register("transaction", transaction_export());
    register(
        "startTransaction",
        Rc::new(|raw: &[u8]| {
            let mut args = decode_args(raw).into_iter();
            let queries = funcref(args.next().as_ref());
            let resource = invoking_resource(args.next().as_ref());
            async_retval(async move {
                let ok = start_transaction(resource, queries).await;
                Ok(vec![0x91, if ok { 0xC3 } else { 0xC2 }])
            })
        }),
    );
    register("prepare", prepare_export());
    register("rawExecute", query_export(None));
    register(
        "store",
        Rc::new(|raw: &[u8]| {
            let args = decode_args(raw);
            match funcref(args.get(1)) {
                Some(cb) => {
                    let mut value = Vec::new();
                    write_value(&mut value, args.first());
                    cb.call_raw(&[&[0x91][..], &value].concat())
                        .map_err(|e| e.to_string())?;
                    Ok(vec![0x90])
                }
                None => Err("cb is not a function".into()),
            }
        }),
    );
    register("execute", query_export(Some(Kind::All)));
    register("fetch", query_export(Some(Kind::All)));
}

// --- startup -----------------------------------------------------------------------------------------------

async fn connect_pool() -> bool {
    let cs = {
        let v = convar("mysql_connection_string", "");
        if v.is_empty() {
            "mysql://root@localhost".to_string()
        } else {
            v
        }
    };
    let options = connection_options(&cs);
    let named = option(&options, "namedPlaceholders") != Some("false");
    CONFIG.with(|c| c.borrow_mut().named_placeholders = named);

    let opts = Opts {
        host: option(&options, "host")
            .filter(|h| !h.is_empty())
            .unwrap_or("localhost")
            .to_string(),
        port: option(&options, "port")
            .and_then(|p| p.parse().ok())
            .unwrap_or(3306),
        user: option(&options, "user").unwrap_or("").to_string(),
        password: option(&options, "password").unwrap_or("").to_string(),
        database: option(&options, "database").map(String::from),
    };
    let limit = option(&options, "connectionLimit")
        .and_then(|v| v.parse().ok())
        .unwrap_or(10);
    let init = isolation_statement(convar_int("mysql_transaction_isolation_level", 2)).to_string();

    let first = async {
        let mut conn = Conn::connect(&opts).await?;
        conn.exec(&init).await?;
        let mut sink = Collect::default();
        conn.query("SELECT VERSION() as version", &mut sink).await?;
        Ok::<_, conn::Error>((conn, sink))
    }
    .await;

    match first {
        Ok((conn, sink)) => {
            // The values of the one row, read back from its MessagePack map.
            let version = sink
                .results
                .first()
                .and_then(|r| r.row(0))
                .and_then(|row| rmpv::decode::read_value(&mut &row[..]).ok())
                .and_then(|v| value_of(&v, "version").and_then(|v| v.as_str().map(String::from)))
                .unwrap_or_default();
            let db_version = format!("^5[{version}]");
            trace(&format!(
                "{db_version} ^2Database server connection established!^0"
            ));
            CONFIG.with(|c| c.borrow_mut().db_version = db_version);
            pool::init(opts, init, limit);
            // The first connection joins the pool.
            if let Ok(pooled) = pool::get().await {
                drop(pooled);
            }
            drop(conn);
            true
        }
        Err(e) => {
            let errno = match &e {
                conn::Error::Server { code, .. } => format!(" {code}"),
                _ => String::new(),
            };
            trace(&format!(
                "^3Unable to establish a connection to the database!\n^1Error{errno}: {}^0",
                e.message()
            ));
            false
        }
    }
}

fn value_of<'a>(map: &'a Value, key: &str) -> Option<&'a Value> {
    map_get(map, key)
}

fn register_debug_command() {
    let _ = fivers::commands::register_command(
        "oxmysql_debug",
        true,
        |source: i32, args: Vec<String>| {
            if source != 0 {
                trace("^3This command can only be run server side^0");
                return;
            }
            let current = CONFIG.with(|c| c.borrow().debug.clone());
            let mut list = match current {
                Debug::List(l) => l,
                _ => Vec::new(),
            };
            match args.first().map(String::as_str) {
                Some("add") => {
                    let name = args.get(1).cloned().unwrap_or_default();
                    list.push(name.clone());
                    natives::set_convar(
                        "mysql_debug",
                        serde_json::to_string(&list).unwrap_or_default(),
                    );
                    trace(&format!("^3Added {name} to mysql_debug^0"));
                }
                Some("remove") => {
                    let name = args.get(1).cloned().unwrap_or_default();
                    if let Some(i) = list.iter().position(|n| *n == name) {
                        list.remove(i);
                        let value = if list.is_empty() {
                            "false".to_string()
                        } else {
                            serde_json::to_string(&list).unwrap_or_default()
                        };
                        natives::set_convar("mysql_debug", value);
                        trace(&format!("^3Removed {name} from mysql_debug^0"));
                    }
                }
                _ => trace("^3Usage: oxmysql add|remove <resource>^0"),
            }
        },
    );
}

#[fivers::main]
fn main() -> FResult<()> {
    CONFIG.with(|c| {
        c.borrow_mut().resultset_warning =
            convar_int("mysql_resultset_warning", 1000).max(0) as usize
    });
    register_exports();
    register_debug_command();
    fivers::spawn(async {
        refresh_config();
        while !connect_pool().await {
            fivers::wait(30_000).await;
        }
    });
    fivers::spawn(async {
        loop {
            fivers::wait(1000).await;
            refresh_config();
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_strings() {
        let o = connection_options(
            "mysql://user:p%40ss@127.0.0.1:3307/db?connectionLimit=5&namedPlaceholders=false",
        );
        assert_eq!(option(&o, "user"), Some("user"));
        assert_eq!(option(&o, "password"), Some("p@ss"));
        assert_eq!(option(&o, "host"), Some("127.0.0.1"));
        assert_eq!(option(&o, "port"), Some("3307"));
        assert_eq!(option(&o, "database"), Some("db"));
        assert_eq!(option(&o, "connectionLimit"), Some("5"));
        assert_eq!(option(&o, "namedPlaceholders"), Some("false"));

        let o = connection_options("server=localhost;uid=root;pwd=secret;database=es_extended");
        assert_eq!(option(&o, "host"), Some("localhost"));
        assert_eq!(option(&o, "user"), Some("root"));
        assert_eq!(option(&o, "password"), Some("secret"));
        assert_eq!(option(&o, "database"), Some("es_extended"));

        let o = connection_options("mysql://root@localhost");
        assert_eq!(option(&o, "user"), Some("root"));
        assert_eq!(option(&o, "password"), None);
        assert_eq!(option(&o, "database"), None);
    }

    #[test]
    fn execute_kinds() {
        assert!(execute_kind("INSERT INTO t VALUES (?)") == Kind::Insert);
        assert!(execute_kind("  delete FROM t") == Kind::Update);
        assert!(execute_kind("SELECT 1") == Kind::All);
        assert!(execute_kind("UPDATE") == Kind::All);
    }

    #[test]
    fn execute_parameters() {
        let s = |v: &str| Value::from(v);
        // A flat list is one set.
        let sets = parse_execute(2, Some(&Value::Array(vec![1.into(), s("a")])));
        assert_eq!(sets, vec![Some(vec![1.into(), s("a")])]);
        // A list of lists is a batch.
        let sets = parse_execute(
            1,
            Some(&Value::Array(vec![
                Value::Array(vec![1.into()]),
                Value::Array(vec![2.into()]),
            ])),
        );
        assert_eq!(sets.len(), 2);
        // Tables with numbered keys.
        let sets = parse_execute(
            2,
            Some(&Value::Array(vec![Value::Map(vec![
                (2.into(), s("b")),
                (1.into(), s("a")),
            ])])),
        );
        assert_eq!(sets, vec![Some(vec![s("a"), s("b")])]);
        assert!(parse_execute(1, None).is_empty());
    }

    #[test]
    fn parse_float_like_js() {
        assert_eq!(js_parse_float("0.1234"), 0.1234);
        assert_eq!(js_parse_float("1,234.5678"), 1.0);
        assert_eq!(js_parse_float(" -2.5e3x"), -2500.0);
        assert!(js_parse_float("abc").is_nan());
    }

    #[test]
    fn script_error_prefix() {
        assert_eq!(
            strip_script_error("SCRIPT ERROR: citizen:/scripting/lua/scheduler.lua:61: boom"),
            "boom"
        );
        assert_eq!(strip_script_error("plain"), "plain");
    }
}

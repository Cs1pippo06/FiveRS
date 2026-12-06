//! Turns the JSON of `codegen_out_fivers.lua` into Rust wrappers.
//!
//! The wrappers follow the official Lua output (`codegen_out_lua.lua`), so a
//! native takes the same parameters and gives the same values in Rust as in
//! Lua:
//!
//! - Pointer arguments are not parameters: they are out-params whose values
//!   come after the primary result, in argument order. The exception is a
//!   native whose only pointer is its last argument and is an `int*` or a
//!   `float*`: that pointer is a parameter that gives the initial value.
//! - Pointers of other types (`BOOL*`, `Any*`...) are int out-params.
//! - `Hash` parameters take a number or a name hashed like `GetHashKey`;
//!   string parameters take text, a number (as its text, `0` as nil) or
//!   `None` (nil); `func` parameters take a function reference; `object`
//!   parameters are serialized with MessagePack and sent with their length.
//! - Booleans are an int compared with zero, `long` results are 64-bit.

use std::collections::BTreeMap;
use std::collections::HashSet;
use std::fmt::Write;

use serde::Deserialize;

/// What `codegen_out_fivers.lua` prints.
#[derive(Debug, Deserialize)]
pub struct Document {
    pub apiset: String,
    pub natives: Vec<Native>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Native {
    pub name: String,
    pub hash: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub arguments: Vec<Argument>,
    #[serde(default)]
    pub returns: Option<Type>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub params: Vec<ParamDoc>,
    #[serde(default)]
    pub returns_doc: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Argument {
    pub arg_name: String,
    /// The declared type, such as `Ped`, `Hash` or `charPtr`.
    pub name: String,
    /// The underlying type, such as `int`, `string` or `func`.
    pub native_type: String,
    #[serde(default)]
    pub pointer: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Type {
    pub name: String,
    pub native_type: String,
    #[serde(default)]
    pub sub_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ParamDoc {
    pub name: String,
    pub text: String,
}

/// Rust keywords, strict and reserved, that cannot be names.
const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Names the generated bodies use for their own locals.
const LOCALS: &[&str] = &["results"];

fn not_keyword(name: String) -> String {
    if KEYWORDS.contains(&name.as_str()) || LOCALS.contains(&name.as_str()) {
        name + "_"
    } else {
        name
    }
}

/// The Rust name of a native or alias: `GET_PLAYER_NAME` → `get_player_name`,
/// `_ADD_BLIP_FOR_AREA` → `add_blip_for_area`, `0xABCD` → `n_0xabcd`.
pub fn function_name(native: &str) -> String {
    let lower = native.trim_start_matches('_').to_ascii_lowercase();
    if lower.starts_with("0x") {
        format!("n_{lower}")
    } else {
        not_keyword(lower)
    }
}

/// The name of the Lua, JS and C# function, as `printFunctionName` of the
/// official codegen: `GET_PLAYER_NAME` → `GetPlayerName`, `0xABCD` →
/// `N_0xabcd`.
pub fn pascal_name(native: &str) -> String {
    let lower = native.to_ascii_lowercase().replace("0x", "n_0x");
    let mut out = String::with_capacity(lower.len());
    let mut chars = lower.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.peek() {
            Some(&next) if c == '_' && next.is_ascii_alphabetic() => {
                out.push(next.to_ascii_uppercase());
                chars.next();
            }
            _ => out.push(c),
        }
    }
    // `gsub('(%a)(.+)', ...)`: the first letter, wherever it is, unless it
    // ends the name.
    if let Some(i) = out.find(|c: char| c.is_ascii_alphabetic()) {
        if i + 1 < out.len() {
            let upper = out[i..=i].to_ascii_uppercase();
            out.replace_range(i..=i, &upper);
        }
    }
    out
}

/// A parameter name: `colShapeId` → `col_shape_id`, `netID` → `net_id`.
pub fn param_name(arg: &str) -> String {
    let chars: Vec<char> = arg.chars().collect();
    let mut out = String::with_capacity(arg.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            if prev.is_ascii_lowercase()
                || prev.is_ascii_digit()
                || (prev.is_ascii_uppercase() && next_lower)
            {
                out.push('_');
            }
        }
        out.push(c.to_ascii_lowercase());
    }
    not_keyword(out)
}

fn parse_hash(native: &Native) -> Result<u64, String> {
    let digits = native
        .hash
        .strip_prefix("0x")
        .or_else(|| native.hash.strip_prefix("0X"))
        .ok_or_else(|| format!("{}: hash {:?} is not hexadecimal", native.name, native.hash))?;
    u64::from_str_radix(digits, 16)
        .map_err(|e| format!("{}: hash {:?}: {e}", native.name, native.hash))
}

/// Input parameter types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum In {
    Int,
    Hash,
    /// An entity handle: an `Entity`, `Ped`, `Vehicle` or `Object`
    /// argument, which takes a handle or one of the entity types.
    Entity,
    Float,
    Bool,
    Str,
    /// A string with its length in the next argument: a byte buffer, such
    /// as the MessagePack payload of `SET_STATE_BAG_VALUE`.
    Bytes,
    Func,
    Object,
}

/// Out-param types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Out {
    Int,
    Bool,
    Float,
    Vector,
}

impl Out {
    fn rust_type(self) -> &'static str {
        match self {
            Out::Int => "i32",
            Out::Bool => "bool",
            Out::Float => "f32",
            Out::Vector => "Vector3",
        }
    }

    fn read(self, index: usize) -> String {
        match self {
            Out::Int => format!("results.int({index})"),
            Out::Bool => format!("results.bool({index})"),
            Out::Float => format!("results.float({index})"),
            Out::Vector => format!("results.vector3({index})"),
        }
    }
}

/// Primary result types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ret {
    Void,
    Int,
    Hash,
    Long,
    Float,
    Bool,
    Vector3,
    String,
    Object,
}

impl Ret {
    fn of(native: &Native) -> Result<Ret, String> {
        let Some(t) = &native.returns else {
            return Ok(Ret::Void);
        };
        Ok(match t.native_type.as_str() {
            "bool" => Ret::Bool,
            "int" if t.sub_type.as_deref() == Some("long") => Ret::Long,
            "int" if t.name == "Hash" => Ret::Hash,
            "int" => Ret::Int,
            // Pointers are 64 bits, as `_rl` of the Lua output.
            "Any*" => Ret::Long,
            "float" => Ret::Float,
            "vector3" => Ret::Vector3,
            "string" => Ret::String,
            "object" => Ret::Object,
            other => return Err(format!("{}: unsupported return type {other}", native.name)),
        })
    }

    fn kind(self) -> &'static str {
        match self {
            Ret::Void => "Void",
            Ret::Int | Ret::Hash | Ret::Bool => "Int",
            Ret::Long => "Long",
            Ret::Float => "Float",
            Ret::Vector3 => "Vector3",
            Ret::String => "String",
            Ret::Object => "Object",
        }
    }

    fn rust_type(self) -> Option<&'static str> {
        match self {
            Ret::Void => None,
            Ret::Int => Some("i32"),
            Ret::Hash => Some("u32"),
            Ret::Long => Some("i64"),
            Ret::Float => Some("f32"),
            Ret::Bool => Some("bool"),
            Ret::Vector3 => Some("Vector3"),
            Ret::String => Some("Option<String>"),
            Ret::Object => Some("T"),
        }
    }

    fn read(self) -> Option<&'static str> {
        match self {
            Ret::Void => None,
            Ret::Int => Some("results.int(0)"),
            Ret::Hash => Some("results.int(0) as u32"),
            Ret::Long => Some("results.long(0)"),
            Ret::Float => Some("results.float(0)"),
            Ret::Bool => Some("results.bool(0)"),
            Ret::Vector3 => Some("results.vector3(0)"),
            Ret::String => Some("results.string()"),
            Ret::Object => Some("results.object()?"),
        }
    }
}

/// One argument of the native as the wrapper handles it.
enum Slot {
    /// A parameter.
    In { name: String, ty: In },
    /// A parameter that initialises an out-param.
    InOut { name: String, ty: Out },
    /// An out-param that is not a parameter.
    Out { ty: Out },
    /// The length of the byte buffer before it, which the wrapper gives.
    Length,
}

fn in_type(native: &Native, arg: &Argument) -> Result<In, String> {
    Ok(match (arg.name.as_str(), arg.native_type.as_str()) {
        ("Hash", "int") => In::Hash,
        ("Entity" | "Ped" | "Vehicle" | "Object", "int") => In::Entity,
        (_, "int") => In::Int,
        (_, "bool") => In::Bool,
        (_, "float") => In::Float,
        (_, "string") => In::Str,
        (_, "func") => In::Func,
        (_, "object") => In::Object,
        (_, other) => {
            return Err(format!(
                "{}: unsupported argument type {other} ({})",
                native.name, arg.arg_name
            ))
        }
    })
}

/// `isSinglePointerNative` of the official codegen.
fn single_pointer(native: &Native) -> bool {
    native.arguments.iter().filter(|a| a.pointer).count() == 1
        && native.arguments.last().is_some_and(|a| a.pointer)
}

fn slots(native: &Native) -> Result<Vec<Slot>, String> {
    let single = single_pointer(native);
    let mut used = HashSet::new();
    let mut unique = |arg: &str| {
        let base = param_name(arg);
        let mut name = base.clone();
        let mut n = 2;
        while !used.insert(name.clone()) {
            name = format!("{base}_{n}");
            n += 1;
        }
        name
    };

    let mut length_next = false;
    native
        .arguments
        .iter()
        .enumerate()
        .map(|(i, arg)| {
            if std::mem::take(&mut length_next) {
                return Ok(Slot::Length);
            }
            if !arg.pointer {
                let mut ty = in_type(native, arg)?;
                // A buffer and its length: `charPtr data, int dataLength`.
                if ty == In::Str
                    && native.arguments.get(i + 1).is_some_and(|next| {
                        !next.pointer
                            && next.native_type == "int"
                            && next.arg_name.ends_with("Length")
                    })
                {
                    ty = In::Bytes;
                    length_next = true;
                }
                return Ok(Slot::In {
                    name: unique(&arg.arg_name),
                    ty,
                });
            }
            Ok(match (arg.native_type.as_str(), single) {
                ("int", true) => Slot::InOut {
                    name: unique(&arg.arg_name),
                    ty: Out::Int,
                },
                ("float", true) => Slot::InOut {
                    name: unique(&arg.arg_name),
                    ty: Out::Float,
                },
                ("float", false) => Slot::Out { ty: Out::Float },
                ("vector3", _) => Slot::Out { ty: Out::Vector },
                // Read as an int, given as a boolean like the results.
                ("bool", _) => Slot::Out { ty: Out::Bool },
                _ => Slot::Out { ty: Out::Int },
            })
        })
        .collect()
}

/// Writes documentation lines, with the code blocks of the native docs
/// marked as text so rustdoc does not take them for Rust.
fn doc_lines(out: &mut String, indent: &str, text: &str) {
    let mut fenced = false;
    for line in text.lines() {
        // Tabs are 4 spaces, as rustdoc renders them anyway.
        let line = line.trim_end().replace('\t', "    ");
        let line = line.as_str();
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            let lead = &line[..line.len() - trimmed.len()];
            if fenced {
                let _ = writeln!(out, "{indent}/// {lead}```");
            } else {
                let _ = writeln!(out, "{indent}/// {lead}```text");
            }
            fenced = !fenced;
        } else if line.is_empty() {
            let _ = writeln!(out, "{indent}///");
        } else {
            let _ = writeln!(out, "{indent}/// {line}");
        }
    }
    if fenced {
        let _ = writeln!(out, "{indent}/// ```");
    }
}

/// One generated native.
struct Wrapper {
    rust: String,
    code: String,
}

fn wrapper(native: &Native) -> Result<Wrapper, String> {
    let hash = parse_hash(native)?;
    let ret = Ret::of(native)?;
    let slots = slots(native)?;
    let rust = function_name(&native.name);
    let pascal = pascal_name(&native.name);

    let mut generics = Vec::new();
    let mut params = Vec::new();
    let mut names = Vec::new();
    let mut bindings = Vec::new();
    let mut chain = Vec::new();
    let mut values = Vec::new();
    let mut types = Vec::new();

    if let (Some(read), Some(ty)) = (ret.read(), ret.rust_type()) {
        values.push(read.to_string());
        types.push(ty.to_string());
    }
    if ret == Ret::Object {
        generics.push("T: DeserializeOwned".to_string());
    }
    let mut index = values.len();
    let mut out = |ty: Out, values: &mut Vec<String>, types: &mut Vec<String>| {
        values.push(ty.read(index));
        types.push(ty.rust_type().to_string());
        index += 1;
    };

    for slot in &slots {
        match slot {
            Slot::In { name, ty } => {
                names.push(name.clone());
                let param_ty = match ty {
                    In::Int => {
                        chain.push(format!(".int(i64::from({name}))"));
                        "i32"
                    }
                    In::Hash => {
                        // Signed like the value of `GetHashKey` in Lua.
                        chain.push(format!(".int(i64::from({name}.to_hash() as i32))"));
                        "impl HashArg"
                    }
                    In::Entity => {
                        chain.push(format!(".int(i64::from({name}.to_handle()))"));
                        "impl EntityArg"
                    }
                    In::Float => {
                        chain.push(format!(".float({name})"));
                        "f32"
                    }
                    In::Bool => {
                        chain.push(format!(".bool({name})"));
                        "bool"
                    }
                    In::Str => {
                        bindings.push(format!("let {name} = {name}.to_str_arg();"));
                        chain.push(format!(".str_opt({name}.as_deref())"));
                        "impl StrArg"
                    }
                    In::Bytes => {
                        bindings.push(format!("let {name} = {name}.as_ref();"));
                        chain.push(format!(".bytes({name})"));
                        chain.push(format!(".int({name}.len() as i64)"));
                        "impl AsRef<[u8]>"
                    }
                    In::Func => {
                        bindings.push(format!("let {name} = {name}.to_ref_string();"));
                        chain.push(format!(".str(&{name})"));
                        "impl FuncArg"
                    }
                    In::Object => {
                        bindings.push(format!("let {name} = msgpack::pack({name})?;"));
                        chain.push(format!(".bytes(&{name})"));
                        chain.push(format!(".int({name}.len() as i64)"));
                        "&(impl Serialize + ?Sized)"
                    }
                };
                params.push(format!("{name}: {param_ty}"));
            }
            Slot::InOut { name, ty } => {
                names.push(name.clone());
                params.push(format!("{name}: {}", ty.rust_type()));
                chain.push(match ty {
                    Out::Float => format!(".out_float({name})"),
                    _ => format!(".out_int({name})"),
                });
                out(*ty, &mut values, &mut types);
            }
            Slot::Out { ty } => {
                chain.push(match ty {
                    Out::Float => ".out_float(0.0)".to_string(),
                    Out::Vector => ".out_vector()".to_string(),
                    Out::Int | Out::Bool => ".out_int(0)".to_string(),
                });
                out(*ty, &mut values, &mut types);
            }
            Slot::Length => {}
        }
    }

    let (ret_ty, ret_expr) = match values.len() {
        0 => ("()".to_string(), "()".to_string()),
        1 => (types[0].clone(), values[0].clone()),
        _ => (
            format!("({})", types.join(", ")),
            format!("({})", values.join(", ")),
        ),
    };
    let generics = if generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", generics.join(", "))
    };
    let params = params.join(", ");
    let names = names.join(", ");

    let mut code = String::new();
    let w = &mut code;

    // The panicking function, with the documentation.
    if !native.summary.trim().is_empty() {
        doc_lines(w, "", native.summary.trim());
        let _ = writeln!(w, "///");
    }
    // The length of a byte buffer is not a parameter: the wrapper gives it.
    let lengths: Vec<&str> = native
        .arguments
        .iter()
        .zip(&slots)
        .filter(|(_, slot)| matches!(slot, Slot::Length))
        .map(|(arg, _)| arg.arg_name.as_str())
        .collect();
    let documented: Vec<_> = native
        .params
        .iter()
        .filter(|p| !p.text.trim().is_empty() && !lengths.contains(&p.name.as_str()))
        .collect();
    if !documented.is_empty() {
        let _ = writeln!(w, "/// # Parameters\n///");
        let renamed: BTreeMap<&str, String> = native
            .arguments
            .iter()
            .zip(&slots)
            .filter_map(|(arg, slot)| match slot {
                Slot::In { name, .. } | Slot::InOut { name, .. } => {
                    Some((arg.arg_name.as_str(), name.clone()))
                }
                Slot::Out { .. } | Slot::Length => None,
            })
            .collect();
        for p in documented {
            let label = match renamed.get(p.name.as_str()) {
                Some(name) => format!("`{name}`"),
                // An out-param: its value is in the result.
                None => format!("`{}` (out)", param_name(&p.name)),
            };
            let mut lines = p.text.trim().lines();
            let first = lines
                .next()
                .unwrap_or_default()
                .trim_end()
                .replace('\t', "    ");
            let _ = writeln!(w, "/// - {label}: {first}");
            for line in lines {
                let line = line.trim().replace('\t', "    ");
                if line.is_empty() {
                    let _ = writeln!(w, "///");
                } else {
                    let _ = writeln!(w, "///   {line}");
                }
            }
        }
        let _ = writeln!(w, "///");
    }
    if !native.returns_doc.trim().is_empty() {
        let _ = writeln!(w, "/// # Returns\n///");
        doc_lines(w, "", native.returns_doc.trim());
        let _ = writeln!(w, "///");
    }
    let _ = writeln!(
        w,
        "/// Native `{}` (`0x{hash:X}`). Panics if the native fails, as Lua\n\
         /// raises an error; [`try_{rust}`] returns the error instead.",
        native.name
    );
    let _ = writeln!(w, "#[doc(alias = \"{pascal}\")]");
    let _ = writeln!(w, "#[doc(alias = \"{}\")]", native.name);
    let _ = writeln!(w, "#[track_caller]");
    let arrow = if ret_ty == "()" {
        String::new()
    } else {
        format!(" -> {ret_ty}")
    };
    let _ = writeln!(w, "pub fn {rust}{generics}({params}){arrow} {{");
    let _ = writeln!(w, "    ok(try_{rust}({names}))");
    let _ = writeln!(w, "}}\n");

    // The fallible function.
    let _ = writeln!(
        w,
        "/// Like [`{rust}`], but returns the error instead of panicking."
    );
    let _ = writeln!(w, "#[doc(alias = \"{pascal}\")]");
    let _ = writeln!(
        w,
        "pub fn try_{rust}{generics}({params}) -> Result<{ret_ty}> {{"
    );
    for binding in &bindings {
        let _ = writeln!(w, "    {binding}");
    }
    let call = if ret_expr == "()" {
        "    NativeCall::new()".to_string()
    } else {
        "    let results = NativeCall::new()".to_string()
    };
    let _ = writeln!(w, "{call}");
    for link in &chain {
        let _ = writeln!(w, "        {link}");
    }
    let _ = writeln!(
        w,
        "        .invoke(0x{hash:X}, ResultKind::{})?;",
        ret.kind()
    );
    // `object()` already returns the `Result`.
    match ret_expr.strip_suffix('?') {
        Some(result) if ret == Ret::Object => {
            let _ = writeln!(w, "    {result}");
        }
        _ => {
            let _ = writeln!(w, "    Ok({ret_expr})");
        }
    }
    let _ = writeln!(w, "}}\n");

    // Other names of the native, as the Lua output defines them.
    for alias in &native.aliases {
        let alias_rust = function_name(alias);
        if alias_rust == rust {
            continue;
        }
        let _ = writeln!(
            w,
            "#[doc(hidden)]\npub use self::{rust} as {alias_rust};\n\
             #[doc(hidden)]\npub use self::try_{rust} as try_{alias_rust};\n"
        );
    }

    Ok(Wrapper { rust, code })
}

/// The module of one API set.
pub fn generate(doc: &Document) -> Result<String, String> {
    let mut wrappers = doc
        .natives
        .iter()
        .map(wrapper)
        .collect::<Result<Vec<_>, _>>()?;
    wrappers.sort_by(|a, b| a.rust.cmp(&b.rust));

    // Every name must be unique once leading underscores are dropped.
    let mut seen = BTreeMap::new();
    for native in &doc.natives {
        let names = std::iter::once(&native.name).chain(&native.aliases);
        for name in names.map(|n| function_name(n)) {
            if let Some(other) = seen.insert(name.clone(), &native.name) {
                if other != &native.name {
                    return Err(format!(
                        "{} and {other} both give the name {name}",
                        native.name
                    ));
                }
            }
        }
    }

    let mut out = String::new();
    let _ = writeln!(
        out,
        "//! Natives of the `{apiset}` API set.\n\
         //!\n\
         //! Written by `native-gen` (tools/native-gen) from the Cfx.re native\n\
         //! declarations. Do not edit: run the generator again.\n\
         //!\n\
         //! Each native has a function that panics if the native fails, as Lua\n\
         //! raises an error, and a `try_` function that returns the error. The\n\
         //! parameters and results are those of the Lua functions; the Lua name\n\
         //! of each function is a search alias of the documentation.\n\
         \n\
         // The descriptions come from the native documentation, which is not\n\
         // written for rustdoc.\n\
         #![allow(rustdoc::all)]\n\
         #![allow(clippy::doc_lazy_continuation, clippy::doc_overindented_list_items)]\n\
         #![allow(clippy::too_many_arguments, clippy::needless_borrow)]\n\
         \n\
         #[allow(unused_imports)]\n\
         use serde::{{de::DeserializeOwned, Serialize}};\n\
         \n\
         #[allow(unused_imports)]\n\
         use super::ok;\n\
         #[allow(unused_imports)]\n\
         use crate::args::{{EntityArg, FuncArg, HashArg, StrArg}};\n\
         use crate::error::Result;\n\
         #[allow(unused_imports)]\n\
         use crate::msgpack;\n\
         use crate::native::{{NativeCall, ResultKind}};\n\
         #[allow(unused_imports)]\n\
         use crate::types::Vector3;\n",
        apiset = doc.apiset
    );
    for wrapper in &wrappers {
        out.push('\n');
        out.push_str(wrapper.code.trim_end());
        out.push('\n');
    }
    Ok(out)
}

/// The module of one API set under the Lua names, for `fivers::raw`: a
/// re-export of each function of [`generate`] as its PascalCase name.
pub fn generate_raw(doc: &Document) -> Result<String, String> {
    // Lua name -> (Rust function, whether it is an alias).
    let mut names = BTreeMap::new();
    for native in &doc.natives {
        let rust = function_name(&native.name);
        let main = pascal_name(&native.name);
        let aliases = native.aliases.iter().map(|a| (pascal_name(a), true));
        for (pascal, alias) in std::iter::once((main.clone(), false)).chain(aliases) {
            if alias && pascal == main {
                continue;
            }
            match names.get(&pascal) {
                Some((other, _)) if other != &rust => {
                    return Err(format!(
                        "{} and the native of {other} both give the Lua name {pascal}",
                        native.name
                    ));
                }
                Some(_) => {}
                None => {
                    names.insert(pascal, (rust.clone(), alias));
                }
            }
        }
    }

    let mut out = String::new();
    let _ = writeln!(
        out,
        "//! Natives of the `{apiset}` API set under their Lua names.\n\
         //!\n\
         //! Written by `native-gen` (tools/native-gen) from the Cfx.re native\n\
         //! declarations. Do not edit: run the generator again.\n\
         \n\
         #![allow(non_snake_case)]\n",
        apiset = doc.apiset
    );
    for (pascal, (rust, alias)) in &names {
        if *alias {
            out.push_str("#[doc(hidden)]\n");
        }
        let _ = writeln!(
            out,
            "pub use crate::natives::{}::{rust} as {pascal};",
            doc.apiset
        );
    }
    Ok(out)
}

/// The documentation site's reference of one API set: an `index.md` and one
/// page per [category], as (file name, Markdown) pairs.
///
/// Each native shows the Rust functions, the Lua name and a link to the
/// official documentation. The descriptions themselves are not copied: they
/// belong to the native documentation of Cfx.re.
pub fn reference(doc: &Document) -> Result<Vec<(String, String)>, String> {
    let mut pages: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
    for native in &doc.natives {
        let wrapper = wrapper(native)?;
        let signatures = wrapper
            .code
            .lines()
            .filter_map(|line| line.strip_prefix("pub fn "))
            .map(|line| format!("fn {}", line.trim_end().trim_end_matches('{').trim_end()))
            .collect::<Vec<_>>();
        pages
            .entry(category(&native.name).to_owned())
            .or_default()
            .push(Entry {
                lua: pascal_name(&native.name),
                native,
                signatures,
            });
    }

    let mut files = Vec::new();
    let mut index = format!(
        "---\n\
         title: Natives\n\
         sidebar_position: 1\n\
         ---\n\
         \n\
         # Natives\n\
         \n\
         Every native of the `{apiset}` API set, {count} in all, is a function of \
         `fivers::natives::{apiset}`, generated from the official native declarations: \
         the same natives, in the same selection, as the Lua, JS and C# runtimes.\n\
         \n\
         Each native has two functions. The plain one, such as `get_player_name`, panics \
         when the native fails, as Lua raises an error; the `try_` one, such as \
         `try_get_player_name`, returns a `Result` instead. Under its Lua name, the same \
         function is in `fivers::raw`: `fivers::raw::GetPlayerName`.\n\
         \n\
         The parameters and results are those of the Lua functions:\n\
         \n\
         | Parameter or result | In Rust |\n\
         |---|---|\n\
         | `char*` | `impl StrArg`: text, `None`, or a number (`0` is sent as `nil`, as in Lua) |\n\
         | `Hash` | `impl HashArg`: a number, or a name hashed like `GetHashKey` |\n\
         | `Entity`, `Ped`, `Vehicle`, `Object` | `impl EntityArg`: a handle, or one of the entity types |\n\
         | `func` | `impl FuncArg`: a `Callback` or a `FuncRef` |\n\
         | `BOOL` | `bool` |\n\
         | `Vector3` | `Vector3` |\n\
         | `object` | any `serde` type |\n\
         | pointers | returned with the result, in a tuple |\n\
         \n\
         The description of each native is in the official documentation, linked from \
         its entry.\n\
         \n\
         | Category | Natives |\n\
         |---|---|\n",
        apiset = doc.apiset,
        count = doc.natives.len()
    );

    for (title, natives) in &mut pages {
        natives.sort_by(|a, b| a.lua.cmp(&b.lua));
        let file = format!("{}.md", title.to_ascii_lowercase().replace(' ', "-"));
        let _ = writeln!(index, "| [{title}]({file}) | {} |", natives.len());

        let mut page = format!(
            "---\n\
             title: {title}\n\
             ---\n\
             \n\
             # {title}\n\
             \n\
             The natives of `fivers::natives::{apiset}` for {subject}. See \
             [Natives](index.md) for how their parameters and results map to Rust.\n",
            apiset = doc.apiset,
            subject = match title.as_str() {
                "Server" => "the server, and those that fit no other page".to_owned(),
                "KVP" => "the resource KVP".to_owned(),
                other => other.to_ascii_lowercase(),
            }
        );
        for Entry {
            lua,
            native,
            signatures,
        } in natives.iter()
        {
            let rust = function_name(&native.name);
            let digits = native
                .hash
                .trim_start_matches("0x")
                .trim_start_matches("0X")
                .to_ascii_uppercase();
            let _ = write!(
                page,
                "\n## {lua} {{#{rust}}}\n\n```rust\n{}\n```\n\n\
                 Lua: `{lua}` · Hash: `0x{digits}` · \
                 [Documentation](https://docs.fivem.net/natives/?_0x{digits})\n",
                signatures.join("\n")
            );
            let aliases: Vec<String> = native
                .aliases
                .iter()
                .map(|alias| pascal_name(alias))
                .filter(|alias| alias != lua)
                .map(|alias| format!("`{alias}`"))
                .collect();
            if !aliases.is_empty() {
                let _ = writeln!(page, "\nAlso known as {}.", aliases.join(", "));
            }
        }
        files.push((file, page));
    }
    files.insert(0, ("index.md".to_owned(), index));
    Ok(files)
}

/// One native of a reference page.
struct Entry<'a> {
    lua: String,
    native: &'a Native,
    signatures: Vec<String>,
}

/// The page of a native, from the words of its name: the first rule that
/// matches wins, so `GET_PLAYER_PED` is a player native and
/// `GET_VEHICLE_PED_IS_IN` a vehicle native.
pub fn category(name: &str) -> &'static str {
    // Each rule needs all the words of one of its groups.
    const RULES: &[(&[&[&str]], &str)] = &[
        (&[&["STATE", "BAG"]], "State bags"),
        (&[&["KVP"]], "KVP"),
        (&[&["CONVAR"]], "Convars"),
        (&[&["RESOURCE"], &["RESOURCES"]], "Resources"),
        (&[&["BLIP"]], "Blips"),
        (&[&["PLAYER"], &["PLAYERS"]], "Players"),
        (
            &[
                &["VEHICLE"],
                &["VEHICLES"],
                &["HELI"],
                &["TRAIN"],
                &["TRAILER"],
                &["BOAT"],
                &["PLANE"],
                &["PLATE"],
                &["SUBMARINE"],
            ],
            "Vehicles",
        ),
        (&[&["PED"], &["PEDS"]], "Peds"),
        (&[&["OBJECT"], &["OBJECTS"]], "Objects"),
        (&[&["ENTITY"], &["ENTITIES"]], "Entities"),
        (&[&["EVENT"], &["EVENTS"]], "Events"),
    ];
    let words: Vec<String> = name
        .trim_start_matches('_')
        .split('_')
        .map(|word| word.to_ascii_uppercase())
        .collect();
    let has = |key: &&str| words.iter().any(|word| word == key);
    RULES
        .iter()
        .find(|(groups, _)| groups.iter().any(|group| group.iter().all(has)))
        .map_or("Server", |(_, category)| category)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(json: &str) -> Document {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn names() {
        assert_eq!(function_name("GET_PLAYER_NAME"), "get_player_name");
        assert_eq!(function_name("_ADD_BLIP_FOR_AREA"), "add_blip_for_area");
        assert_eq!(function_name("0xCE5D0E5E315DB238"), "n_0xce5d0e5e315db238");
        assert_eq!(pascal_name("GET_PLAYER_NAME"), "GetPlayerName");
        assert_eq!(pascal_name("_ADD_BLIP_FOR_AREA"), "AddBlipForArea");
        assert_eq!(pascal_name("0xCE5D0E5E315DB238"), "N_0xce5d0e5e315db238");
        assert_eq!(pascal_name("GET_ENTITY_COORDS"), "GetEntityCoords");
        assert_eq!(param_name("colShapeId"), "col_shape_id");
        assert_eq!(param_name("netID"), "net_id");
        assert_eq!(param_name("minZ"), "min_z");
        assert_eq!(param_name("p0"), "p0");
        assert_eq!(param_name("type"), "type_");
        assert_eq!(param_name("self"), "self_");
        assert_eq!(param_name("results"), "results_");
    }

    #[test]
    fn pointer_arguments() {
        let doc = document(
            r#"{"apiset":"server","natives":[
            {"name":"GET_VEHICLE_LIGHTS_STATE","hash":"0x7C278621","arguments":[
                {"argName":"vehicle","name":"Vehicle","nativeType":"int","pointer":false},
                {"argName":"lightsOn","name":"BOOL","nativeType":"bool","pointer":true},
                {"argName":"highbeamsOn","name":"BOOL","nativeType":"bool","pointer":true}],
             "returns":{"name":"BOOL","nativeType":"bool"},
             "summary":"","params":[],"returnsDoc":""},
            {"name":"REMOVE_BLIP","hash":"0xD8C3C1CD","arguments":[
                {"argName":"blip","name":"Blip","nativeType":"int","pointer":true}],
             "summary":"","params":[],"returnsDoc":""},
            {"name":"GET_COLSHAPE_POLYGON_DATA","hash":"0x1","arguments":[
                {"argName":"colShapeId","name":"int","nativeType":"int","pointer":false},
                {"argName":"minZ","name":"float","nativeType":"float","pointer":true},
                {"argName":"maxZ","name":"float","nativeType":"float","pointer":true}],
             "returns":{"name":"BOOL","nativeType":"bool"}}
            ]}"#,
        );
        let code = generate(&doc).unwrap();

        assert!(code.contains(
            "pub fn get_vehicle_lights_state(vehicle: impl EntityArg) -> (bool, bool, bool) {"
        ));
        assert!(code.contains(".out_int(0)\n        .out_int(0)\n        .invoke(0x7C278621, ResultKind::Int)?;\n    Ok((results.bool(0), results.bool(1), results.bool(2)))"));

        // The only pointer, last: a parameter that sets the initial value.
        assert!(code.contains("pub fn remove_blip(blip: i32) -> i32 {"));
        assert!(code.contains(".out_int(blip)\n        .invoke(0xD8C3C1CD, ResultKind::Void)?;\n    Ok(results.int(0))"));

        assert!(code
            .contains("pub fn get_colshape_polygon_data(col_shape_id: i32) -> (bool, f32, f32) {"));
        assert!(code.contains(".out_float(0.0)\n        .out_float(0.0)\n"));
    }

    #[test]
    fn parameter_and_result_types() {
        let doc = document(
            r#"{"apiset":"server","natives":[
            {"name":"REGISTER_COMMAND","hash":"0x5FA79B0F","arguments":[
                {"argName":"commandName","name":"charPtr","nativeType":"string"},
                {"argName":"handler","name":"func","nativeType":"func"},
                {"argName":"restricted","name":"BOOL","nativeType":"bool"}],
             "summary":"Registers a command.\n\n```ts\nfunction f();\n```",
             "params":[{"name":"commandName","text":"The name."}],"returnsDoc":""},
            {"name":"GET_ENTITIES_IN_RADIUS","hash":"0xDFFBA12F","arguments":[
                {"argName":"x","name":"float","nativeType":"float"},
                {"argName":"models","name":"object","nativeType":"object"},
                {"argName":"model","name":"Hash","nativeType":"int"}],
             "returns":{"name":"object","nativeType":"object"}},
            {"name":"GET_GAME_TIMER","hash":"0xA4EA0691","arguments":[],
             "returns":{"name":"long","nativeType":"int","subType":"long"}},
            {"name":"GET_HASH_KEY","hash":"0x98EFF6F1","arguments":[
                {"argName":"model","name":"charPtr","nativeType":"string"}],
             "returns":{"name":"Hash","nativeType":"int"}},
            {"name":"GET_ENTITY_COORDS","hash":"0x1647F1CB","arguments":[
                {"argName":"entity","name":"Entity","nativeType":"int"}],
             "returns":{"name":"Vector3","nativeType":"vector3"}},
            {"name":"GET_PLAYER_NAME","hash":"0x406B4B20","arguments":[
                {"argName":"playerSrc","name":"Player","nativeType":"string"}],
             "returns":{"name":"charPtr","nativeType":"string"}}
            ]}"#,
        );
        let code = generate(&doc).unwrap();

        assert!(code.contains("pub fn register_command(command_name: impl StrArg, handler: impl FuncArg, restricted: bool) {"));
        assert!(code.contains("    let command_name = command_name.to_str_arg();\n    let handler = handler.to_ref_string();\n    NativeCall::new()\n        .str_opt(command_name.as_deref())\n        .str(&handler)\n        .bool(restricted)\n        .invoke(0x5FA79B0F, ResultKind::Void)?;\n    Ok(())"));
        assert!(code.contains("/// ```text\n/// function f();\n/// ```\n"));
        assert!(code.contains("/// - `command_name`: The name.\n"));
        assert!(code.contains("#[doc(alias = \"RegisterCommand\")]"));

        assert!(code.contains("pub fn get_entities_in_radius<T: DeserializeOwned>(x: f32, models: &(impl Serialize + ?Sized), model: impl HashArg) -> T {"));
        assert!(code.contains("    let models = msgpack::pack(models)?;\n    let results = NativeCall::new()\n        .float(x)\n        .bytes(&models)\n        .int(models.len() as i64)\n        .int(i64::from(model.to_hash() as i32))\n        .invoke(0xDFFBA12F, ResultKind::Object)?;\n    results.object()"));

        assert!(code.contains("pub fn get_game_timer() -> i64 {"));
        assert!(code.contains("ResultKind::Long)?;\n    Ok(results.long(0))"));
        assert!(code.contains("pub fn get_hash_key(model: impl StrArg) -> u32 {"));
        assert!(code.contains("Ok(results.int(0) as u32)"));
        assert!(code.contains("pub fn get_entity_coords(entity: impl EntityArg) -> Vector3 {"));
        assert!(code.contains(
            ".int(i64::from(entity.to_handle()))
"
        ));
        assert!(
            code.contains("pub fn get_player_name(player_src: impl StrArg) -> Option<String> {")
        );

        // Sorted by name.
        let a = code.find("pub fn get_entities_in_radius").unwrap();
        let b = code.find("pub fn get_player_name").unwrap();
        let c = code.find("pub fn register_command").unwrap();
        assert!(a < b && b < c);
    }

    #[test]
    fn byte_buffers() {
        let doc = document(
            r#"{"apiset":"server","natives":[
            {"name":"SET_STATE_BAG_VALUE","hash":"0x8D50E33A","arguments":[
                {"argName":"bagName","name":"charPtr","nativeType":"string"},
                {"argName":"keyName","name":"charPtr","nativeType":"string"},
                {"argName":"valueData","name":"charPtr","nativeType":"string"},
                {"argName":"valueLength","name":"int","nativeType":"int"},
                {"argName":"replicated","name":"BOOL","nativeType":"bool"}],
             "params":[{"name":"valueData","text":"The value."},
                       {"name":"valueLength","text":"The length."}]},
            {"name":"GET_RESOURCE_BY_FIND_INDEX","hash":"0x387246B7","arguments":[
                {"argName":"name","name":"charPtr","nativeType":"string"},
                {"argName":"findIndex","name":"int","nativeType":"int"}],
             "returns":{"name":"charPtr","nativeType":"string"}}
            ]}"#,
        );
        let code = generate(&doc).unwrap();

        // The length goes with the buffer, from its size.
        assert!(code.contains("pub fn set_state_bag_value(bag_name: impl StrArg, key_name: impl StrArg, value_data: impl AsRef<[u8]>, replicated: bool) {"));
        assert!(code.contains("    let value_data = value_data.as_ref();\n    NativeCall::new()\n        .str_opt(bag_name.as_deref())\n        .str_opt(key_name.as_deref())\n        .bytes(value_data)\n        .int(value_data.len() as i64)\n        .bool(replicated)\n"));
        assert!(code.contains("/// - `value_data`: The value.\n"));
        assert!(!code.contains("value_length"));
        // An int after a string that is not its length stays.
        assert!(code.contains("pub fn get_resource_by_find_index(name: impl StrArg, find_index: i32) -> Option<String> {"));
    }

    #[test]
    fn aliases_and_collisions() {
        let doc = document(
            r#"{"apiset":"server","natives":[
            {"name":"_ADD_BLIP_FOR_AREA","hash":"0xCE5D0E5E315DB238","aliases":["0xCE5D0E5E315DB238"],"arguments":[],
             "returns":{"name":"Blip","nativeType":"int"}}]}"#,
        );
        let code = generate(&doc).unwrap();
        assert!(code.contains("pub fn add_blip_for_area() -> i32 {"));
        assert!(code.contains("pub use self::add_blip_for_area as n_0xce5d0e5e315db238;"));
        assert!(code.contains("pub use self::try_add_blip_for_area as try_n_0xce5d0e5e315db238;"));
        assert!(code.contains(".invoke(0xCE5D0E5E315DB238, ResultKind::Int)?;"));

        let doc = document(
            r#"{"apiset":"server","natives":[
            {"name":"_FOO","hash":"0x1","arguments":[]},
            {"name":"FOO","hash":"0x2","arguments":[]}]}"#,
        );
        assert!(generate(&doc).unwrap_err().contains("foo"));
    }

    #[test]
    fn raw_names() {
        let doc = document(
            r#"{"apiset":"server","natives":[
            {"name":"GET_PLAYER_NAME","hash":"0x406B4B20","arguments":[]},
            {"name":"_ADD_BLIP_FOR_AREA","hash":"0xCE5D0E5E315DB238",
             "aliases":["0xCE5D0E5E315DB238","ADD_BLIP_FOR_AREA"],"arguments":[]},
            {"name":"0x2B1813ABA29016C5","hash":"0x2B1813ABA29016C5","arguments":[]}]}"#,
        );
        let code = generate_raw(&doc).unwrap();
        assert!(
            code.contains("\npub use crate::natives::server::get_player_name as GetPlayerName;\n")
        );
        assert!(code
            .contains("\npub use crate::natives::server::add_blip_for_area as AddBlipForArea;\n"));
        // An alias is hidden, and one with the same Lua name is left out.
        assert!(code.contains(
            "#[doc(hidden)]\npub use crate::natives::server::add_blip_for_area as N_0xce5d0e5e315db238;\n"
        ));
        assert_eq!(code.matches(" as AddBlipForArea;").count(), 1);
        assert!(code.contains(
            "\npub use crate::natives::server::n_0x2b1813aba29016c5 as N_0x2b1813aba29016c5;\n"
        ));
        // Sorted by Lua name.
        let a = code.find(" as AddBlipForArea").unwrap();
        let b = code.find(" as GetPlayerName").unwrap();
        assert!(a < b);

        let doc = document(
            r#"{"apiset":"server","natives":[
            {"name":"FOO","hash":"0x1","arguments":[]},
            {"name":"BAR","hash":"0x2","aliases":["_FOO"],"arguments":[]}]}"#,
        );
        assert!(generate_raw(&doc).unwrap_err().contains("Foo"));
    }

    #[test]
    fn unclosed_fence_is_closed() {
        let mut out = String::new();
        doc_lines(&mut out, "", "a\n```\nb");
        assert_eq!(out, "/// a\n/// ```text\n/// b\n/// ```\n");
    }

    #[test]
    fn reference_pages() {
        let doc: Document = serde_json::from_str(
            r#"{"apiset":"server","natives":[
                {"name":"GET_PLAYER_PING","hash":"0xFF1290D4",
                 "arguments":[{"argName":"playerSrc","name":"charPtr","nativeType":"string"}],
                 "returns":{"name":"int","nativeType":"int"}},
                {"name":"GET_CONVAR_INT","hash":"0x935C0AB2",
                 "arguments":[{"argName":"varName","name":"charPtr","nativeType":"string"},
                              {"argName":"default_","name":"int","nativeType":"int"}],
                 "returns":{"name":"int","nativeType":"int"}}
            ]}"#,
        )
        .unwrap();
        let files = reference(&doc).unwrap();
        let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["index.md", "convars.md", "players.md"]);
        assert!(files[0].1.contains("| [Convars](convars.md) | 1 |"));
        assert!(files[0].1.contains("| [Players](players.md) | 1 |"));
        let cfx = &files[2].1;
        assert!(cfx.contains("## GetPlayerPing {#get_player_ping}"));
        assert!(cfx.contains("fn get_player_ping(player_src: impl StrArg) -> i32\n"));
        assert!(cfx.contains("fn try_get_player_ping(player_src: impl StrArg) -> Result<i32>\n"));
        assert!(cfx.contains("[Documentation](https://docs.fivem.net/natives/?_0xFF1290D4)"));
    }

    #[test]
    fn categories() {
        assert_eq!(category("GET_PLAYER_PED"), "Players");
        assert_eq!(category("GET_VEHICLE_PED_IS_IN"), "Vehicles");
        assert_eq!(category("GET_STATE_BAG_VALUE"), "State bags");
        assert_eq!(category("SET_RESOURCE_KVP"), "KVP");
        assert_eq!(category("GET_ENTITY_COORDS"), "Entities");
        assert_eq!(category("GET_GAME_TIMER"), "Server");
        assert_eq!(category("_ADD_BLIP_FOR_AREA"), "Blips");
        assert_eq!(category("STATE_OF_THINGS"), "Server");
    }
}

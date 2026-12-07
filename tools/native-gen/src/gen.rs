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

/// Rust keywords, strict and reserved, that cannot be names.
const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Names the generated bodies use for their own locals.
const LOCALS: &[&str] = &["results", "out_area", "text_area", "ret_value"];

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
    /// A vector, given to the native as its three floats.
    Vector3,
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
        (_, "vector3") => In::Vector3,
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
                    In::Vector3 => {
                        chain.push(format!(".vector3({name})"));
                        "Vector3"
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

    // The panicking function, with the documentation: the Lua name and a
    // link to the official page of the native, whose descriptions are not
    // copied here.
    let digits = native
        .hash
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .to_ascii_uppercase();
    let _ = writeln!(
        w,
        "/// `{pascal}` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x{digits}).\n///"
    );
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

/// Natives whose name, once its leading underscores are dropped, is the name
/// of another native, such as `_GET_PED_EYE_COLOR` of the game and
/// `GET_PED_EYE_COLOR` of Cfx.re, are named by their hash instead: the
/// Lua output defines both under one name, and which one wins depends on
/// the order of its sort. The native whose name has no underscore keeps it.
pub fn resolve_collisions(doc: &mut Document) {
    let plain: HashSet<String> = doc
        .natives
        .iter()
        .filter(|n| !n.name.starts_with('_'))
        .flat_map(|n| std::iter::once(&n.name).chain(&n.aliases))
        .map(|n| function_name(n))
        .collect();
    for native in &mut doc.natives {
        if native.name.starts_with('_') && plain.contains(&function_name(&native.name)) {
            native.name = native.hash.clone();
        }
    }
}

/// Every name must be unique once leading underscores are dropped.
fn check_unique(doc: &Document) -> Result<(), String> {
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
    Ok(())
}

/// The module of one API set.
pub fn generate(doc: &Document) -> Result<String, String> {
    let mut wrappers = doc
        .natives
        .iter()
        .map(wrapper)
        .collect::<Result<Vec<_>, _>>()?;
    wrappers.sort_by(|a, b| a.rust.cmp(&b.rust));

    check_unique(doc)?;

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
         //! of each function is a search alias of the documentation, and each\n\
         //! function links to the official documentation of its native.\n\
         \n\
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

// --- client natives -----------------------------------------------------------

/// Bytes of the stack buffer that a typed string result is written to; a
/// longer string comes through the return buffer.
const TEXT_CAP: usize = 256;

/// One import of the `fivers_native` module of the client bridge.
struct Import {
    /// The Rust name of the import, `n_<hash>`.
    rust: String,
    /// The import name: `<16 hex digits>:<parameters>><result>`.
    name: String,
    params: Vec<&'static str>,
    ret: Option<&'static str>,
}

/// A client native as a typed import of the client bridge, or `None` for a
/// native whose types the bridge does not pass: it then goes through
/// `NativeCall` like a server native. See `typedSource` in
/// tools/cargo-fivers/client/fivers-client.js for the signatures.
fn typed_wrapper(native: &Native) -> Result<Option<(Wrapper, Option<Import>)>, String> {
    let hash = parse_hash(native)?;
    let ret = Ret::of(native)?;
    let result = match ret {
        Ret::Void => 'v',
        Ret::Int | Ret::Hash | Ret::Bool => 'i',
        Ret::Float => 'f',
        Ret::Vector3 => 'V',
        Ret::String => 's',
        Ret::Long | Ret::Object => return Ok(None),
    };
    let slots = slots(native)?;
    let rust = function_name(&native.name);
    let pascal = pascal_name(&native.name);

    let mut signature = String::new();
    let mut params = Vec::new();
    let mut names = Vec::new();
    let mut bindings = Vec::new();
    let mut args = Vec::new();
    let mut ext = Vec::new();
    // The out-params and the word of the out area each starts at.
    let mut outs = Vec::new();
    let mut words = if ret == Ret::Vector3 { 3 } else { 0 };

    for slot in &slots {
        match slot {
            Slot::In { name, ty } => {
                names.push(name.clone());
                let param_ty = match ty {
                    In::Int => {
                        signature.push('i');
                        args.push(name.clone());
                        ext.push("i32");
                        "i32"
                    }
                    In::Hash => {
                        signature.push('i');
                        args.push(format!("{name}.to_hash() as i32"));
                        ext.push("i32");
                        "impl HashArg"
                    }
                    In::Entity => {
                        signature.push('i');
                        args.push(format!("{name}.to_handle()"));
                        ext.push("i32");
                        "impl EntityArg"
                    }
                    In::Bool => {
                        signature.push('i');
                        args.push(format!("i32::from({name})"));
                        ext.push("i32");
                        "bool"
                    }
                    In::Float => {
                        signature.push('f');
                        args.push(name.clone());
                        ext.push("f32");
                        "f32"
                    }
                    In::Str => {
                        signature.push('s');
                        bindings.push(format!("let {name} = {name}.to_str_arg();"));
                        bindings.push(format!("let {name}_ = typed_str({name}.as_deref());"));
                        args.push(format!("{name}_.0"));
                        args.push(format!("{name}_.1"));
                        ext.push("*const u8");
                        ext.push("i32");
                        "impl StrArg"
                    }
                    In::Bytes | In::Func | In::Object | In::Vector3 => return Ok(None),
                };
                params.push(format!("{name}: {param_ty}"));
            }
            Slot::InOut { name, ty } => {
                names.push(name.clone());
                params.push(format!("{name}: {}", ty.rust_type()));
                args.push(name.clone());
                if *ty == Out::Float {
                    signature.push('F');
                    ext.push("f32");
                } else {
                    signature.push('I');
                    ext.push("i32");
                }
                outs.push((*ty, words));
                words += 1;
            }
            Slot::Out { ty } => {
                match ty {
                    Out::Float => {
                        signature.push('F');
                        args.push("0.0".to_string());
                        ext.push("f32");
                    }
                    Out::Int | Out::Bool => {
                        signature.push('I');
                        args.push("0".to_string());
                        ext.push("i32");
                    }
                    Out::Vector => signature.push('V'),
                }
                outs.push((*ty, words));
                words += if *ty == Out::Vector { 3 } else { 1 };
            }
            Slot::Length => return Ok(None),
        }
    }
    if words > 0 {
        args.push("out_area.as_mut_ptr()".to_string());
        ext.push("*mut u32");
    }
    if ret == Ret::String {
        args.push("text_area.as_mut_ptr()".to_string());
        args.push(format!("{TEXT_CAP}"));
        ext.push("*mut u8");
        ext.push("i32");
    }

    let import = Import {
        rust: format!("n_{hash:016x}"),
        name: format!("{hash:016x}:{signature}>{result}"),
        params: ext,
        ret: match result {
            'i' | 's' => Some("i32"),
            'f' => Some("f32"),
            _ => None,
        },
    };

    let mut values = Vec::new();
    let mut types = Vec::new();
    let primary = match ret {
        Ret::Int | Ret::Float => Some("ret_value".to_string()),
        Ret::Hash => Some("ret_value as u32".to_string()),
        Ret::Bool => Some("ret_value != 0".to_string()),
        Ret::Vector3 => Some("typed_vector(&out_area, 0)".to_string()),
        Ret::String => Some("typed_text(ret_value, &text_area)".to_string()),
        _ => None,
    };
    if let (Some(value), Some(ty)) = (primary, ret.rust_type()) {
        values.push(value);
        types.push(ty.to_string());
    }
    for (ty, word) in &outs {
        values.push(match ty {
            Out::Int => format!("out_area[{word}] as i32"),
            Out::Bool => format!("out_area[{word}] != 0"),
            Out::Float => format!("f32::from_bits(out_area[{word}])"),
            Out::Vector => format!("typed_vector(&out_area, {word})"),
        });
        types.push(ty.rust_type().to_string());
    }
    let (ret_ty, ret_expr) = match values.len() {
        0 => ("()".to_string(), "()".to_string()),
        1 => (types[0].clone(), values[0].clone()),
        _ => (
            format!("({})", types.join(", ")),
            format!("({})", values.join(", ")),
        ),
    };

    // The body of the `try_` function.
    let mut body = String::new();
    for binding in &bindings {
        let _ = writeln!(body, "    {binding}");
    }
    if words > 0 {
        let _ = writeln!(body, "    let mut out_area = [0u32; {words}];");
    }
    if ret == Ret::String {
        let _ = writeln!(body, "    let mut text_area = [0u8; {TEXT_CAP}];");
    }
    let call = format!("unsafe {{ ffi::{}({}) }}", import.rust, args.join(", "));
    if result == 'v' || result == 'V' {
        let _ = writeln!(
            body,
            "    // SAFETY: the bridge writes only the out area it is given."
        );
        let _ = writeln!(body, "    {call};");
    } else {
        let _ = writeln!(
            body,
            "    // SAFETY: the bridge writes only the areas it is given."
        );
        let _ = writeln!(body, "    let ret_value = {call};");
    }
    let _ = writeln!(body, "    typed_status()?;");
    let _ = writeln!(body, "    Ok({ret_expr})");

    let names = names.join(", ");
    // A native computed in Rust imports nothing.
    let mut import = Some(import);
    let body = match client_override(native, &names) {
        Some(Override::Body(code)) => {
            import = None;
            code
        }
        Some(Override::Cached(cache)) => {
            let inner: String = body.lines().map(|line| format!("    {line}\n")).collect();
            format!("    {cache}|| {{\n{inner}    }})\n")
        }
        None => body,
    };

    let mut code = String::new();
    let w = &mut code;
    let digits = native
        .hash
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .to_ascii_uppercase();
    let _ = writeln!(
        w,
        "/// `{pascal}` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x{digits}).\n///"
    );
    let _ = writeln!(
        w,
        "/// Native `{}` (`0x{hash:X}`). Panics if the native fails, as Lua\n\
         /// raises an error; [`try_{rust}`] returns the error instead.",
        native.name
    );
    if let Some(note) = override_note(native) {
        let _ = writeln!(w, "///\n/// {note}");
    }
    let _ = writeln!(w, "#[doc(alias = \"{pascal}\")]");
    let _ = writeln!(w, "#[doc(alias = \"{}\")]", native.name);
    let _ = writeln!(w, "#[track_caller]\n#[inline]");
    let params = params.join(", ");
    let arrow = if ret_ty == "()" {
        String::new()
    } else {
        format!(" -> {ret_ty}")
    };
    let _ = writeln!(w, "pub fn {rust}({params}){arrow} {{");
    let _ = writeln!(w, "    ok(try_{rust}({names}))");
    let _ = writeln!(w, "}}\n");
    let _ = writeln!(
        w,
        "/// Like [`{rust}`], but returns the error instead of panicking."
    );
    let _ = writeln!(w, "#[doc(alias = \"{pascal}\")]\n#[inline]");
    let _ = writeln!(w, "pub fn try_{rust}({params}) -> Result<{ret_ty}> {{");
    w.push_str(&body);
    let _ = writeln!(w, "}}\n");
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

    Ok(Some((Wrapper { rust, code }, import)))
}

/// How a client native is computed differently from a call of the game.
enum Override {
    /// The whole body of the `try_` function.
    Body(String),
    /// The typed call, made once and kept: the start of the call of the
    /// function of the crate that keeps it, up to its closure.
    Cached(&'static str),
}

/// Natives whose value the client gives without calling the game, as the
/// Lua runtime does, or that cannot change. `names` are the parameters.
///
/// The math natives here give the same bits as the game's on thousands of
/// inputs, which `/bench_client_check` of benchmarks/client-rust compares in
/// the game; `POW`, `SIN` and the like differ in the last bit and stay calls
/// of the game.
fn client_override(native: &Native, names: &str) -> Option<Override> {
    let body = |code: String| Some(Override::Body(format!("    Ok({code})\n")));
    match native.name.as_str() {
        // Lua_GetHashKey of citizen-scripting-lua hashes the name itself.
        "GET_HASH_KEY" => Some(Override::Body(format!(
            "    let {names} = {names}.to_str_arg();\n    \
             Ok(crate::native::lua_hash_key({names}.as_deref()) as u32)\n"
        ))),
        // The resource of the script's runtime, which is always this one.
        "GET_CURRENT_RESOURCE_NAME" => {
            Some(Override::Cached("crate::native::cached_resource_name("))
        }
        // Values that stand still within a frame.
        "GET_GAME_TIMER" => Some(Override::Cached("crate::native::frame_cached(0, ")),
        "GET_FRAME_COUNT" => Some(Override::Cached("crate::native::frame_cached(1, ")),
        "GET_FRAME_TIME" => Some(Override::Cached("crate::native::frame_cached(2, ")),
        "GET_NETWORK_TIME" => Some(Override::Cached("crate::native::frame_cached(3, ")),
        "VDIST" => body(format!("crate::native::math::vdist2({names}).sqrt()")),
        "VDIST2" => body(format!("crate::native::math::vdist2({names})")),
        "VMAG" => body(format!("crate::native::math::vmag2({names}).sqrt()")),
        "VMAG2" => body(format!("crate::native::math::vmag2({names})")),
        "GET_DISTANCE_BETWEEN_COORDS" => body(format!("crate::native::math::distance({names})")),
        "ABSF" => body(format!("{names}.abs()")),
        "ABSI" => body(format!("{names}.wrapping_abs()")),
        "SQRT" => body(format!("crate::native::math::sqrt({names})")),
        "TO_FLOAT" => body(format!("{names} as f32")),
        "FLOOR" => body(format!("crate::native::math::to_int({names}.floor())")),
        "CEIL" => body(format!("crate::native::math::to_int({names}.ceil())")),
        "ROUND" => body(format!("crate::native::math::round({names})")),
        "SHIFT_LEFT" => {
            let (value, shift) = names.split_once(", ")?;
            body(format!("{value}.wrapping_shl({shift} as u32)"))
        }
        // An arithmetic shift, as `>>` of a signed int in C++.
        "SHIFT_RIGHT" => {
            let (value, shift) = names.split_once(", ")?;
            body(format!("{value}.wrapping_shr({shift} as u32)"))
        }
        _ => None,
    }
}

/// The line of documentation of an [`Override`].
fn override_note(native: &Native) -> Option<&'static str> {
    match native.name.as_str() {
        "GET_HASH_KEY" => Some(
            "Computed in Rust, as the Lua runtime computes it, without calling the game.",
        ),
        "GET_CURRENT_RESOURCE_NAME" => Some(
            "Asked once: the script's resource does not change, so later calls return the same name.",
        ),
        "GET_GAME_TIMER" | "GET_FRAME_COUNT" | "GET_FRAME_TIME" | "GET_NETWORK_TIME" => Some(
            "Asked once per call into the script: the value stands still within a frame of the game.",
        ),
        "VDIST" | "VDIST2" | "VMAG" | "VMAG2" | "GET_DISTANCE_BETWEEN_COORDS" | "ABSF" | "ABSI"
        | "SQRT" | "TO_FLOAT" | "FLOOR" | "CEIL" | "ROUND" | "SHIFT_LEFT" | "SHIFT_RIGHT" => Some(
            "Computed in Rust, without calling the game, with the same result as the game's.",
        ),
        _ => None,
    }
}

/// The module of the `client` API set: typed imports of the client bridge,
/// with `NativeCall` for the natives it does not type.
pub fn generate_client(doc: &Document) -> Result<String, String> {
    let mut wrappers = Vec::new();
    let mut imports = BTreeMap::new();
    for native in &doc.natives {
        match typed_wrapper(native)? {
            Some((wrapper, import)) => {
                wrappers.push(wrapper);
                if let Some(import) = import {
                    imports.insert(import.rust.clone(), import);
                }
            }
            None => wrappers.push(wrapper(native)?),
        }
    }
    wrappers.sort_by(|a, b| a.rust.cmp(&b.rust));
    check_unique(doc)?;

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
         //! of each function is a search alias of the documentation, and each\n\
         //! function links to the official documentation of its native.\n\
         //!\n\
         //! Most natives are typed imports of the client bridge, one per native\n\
         //! that the script uses; the others go through\n\
         //! [`NativeCall`](crate::native::NativeCall).\n\
         \n\
         #![allow(clippy::too_many_arguments, clippy::needless_borrow, clippy::type_complexity)]\n\
         \n\
         #[allow(unused_imports)]\n\
         use serde::{{de::DeserializeOwned, Serialize}};\n\
         \n\
         use super::ok;\n\
         use crate::args::{{EntityArg, FuncArg, HashArg, StrArg}};\n\
         use crate::error::Result;\n\
         #[allow(unused_imports)]\n\
         use crate::msgpack;\n\
         use crate::native::{{typed_status, typed_str, typed_text, typed_vector, NativeCall, ResultKind}};\n\
         use crate::types::Vector3;\n",
        apiset = doc.apiset
    );
    for wrapper in &wrappers {
        out.push('\n');
        out.push_str(wrapper.code.trim_end());
        out.push('\n');
    }

    // The imports, in a module of their own: a function of the extern block
    // on wasm, a stub that fails elsewhere.
    out.push_str(
        "\n/// The typed imports of the client bridge.\n\
         mod ffi {\n\
         \x20   macro_rules! typed_natives {\n\
         \x20       ($($name:ident = $import:literal ($($ty:ty),*) $(-> $ret:ty)?;)*) => {\n\
         \x20           #[cfg(target_arch = \"wasm32\")]\n\
         \x20           #[link(wasm_import_module = \"fivers_native\")]\n\
         \x20           unsafe extern \"C\" {\n\
         \x20               $(#[link_name = $import] pub(super) fn $name($(_: $ty),*) $(-> $ret)?;)*\n\
         \x20           }\n\
         \x20           $(\n\
         \x20               #[cfg(not(target_arch = \"wasm32\"))]\n\
         \x20               #[allow(clippy::too_many_arguments)]\n\
         \x20               pub(super) unsafe fn $name($(_: $ty),*) $(-> $ret)? {\n\
         \x20                   crate::native::typed_unavailable()\n\
         \x20               }\n\
         \x20           )*\n\
         \x20       };\n\
         \x20   }\n\
         \n\
         \x20   typed_natives! {\n",
    );
    for import in imports.values() {
        let ret = import.ret.map(|r| format!(" -> {r}")).unwrap_or_default();
        let _ = writeln!(
            out,
            "        {} = \"{}\" ({}){ret};",
            import.rust,
            import.name,
            import.params.join(", ")
        );
    }
    out.push_str("    }\n}\n");
    Ok(out)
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
    fn client_natives_are_typed_imports() {
        let mut doc = document(
            r#"{"apiset":"client","natives":[
            {"name":"GET_ENTITY_COORDS","hash":"0x3FEF770D40960D5A","arguments":[
                {"argName":"entity","name":"Entity","nativeType":"int"},
                {"argName":"alive","name":"BOOL","nativeType":"bool"}],
             "returns":{"name":"Vector3","nativeType":"vector3"}},
            {"name":"GET_GROUND_Z_FOR_3D_COORD","hash":"0xC906A7DAB05C8D2B","arguments":[
                {"argName":"x","name":"float","nativeType":"float"},
                {"argName":"y","name":"float","nativeType":"float"},
                {"argName":"z","name":"float","nativeType":"float"},
                {"argName":"groundZ","name":"float","nativeType":"float","pointer":true},
                {"argName":"includeWater","name":"BOOL","nativeType":"bool"}],
             "returns":{"name":"BOOL","nativeType":"bool"}},
            {"name":"GET_PLAYER_NAME","hash":"0x6D0DE6A7B5DA71F8","arguments":[
                {"argName":"player","name":"Player","nativeType":"int"}],
             "returns":{"name":"charPtr","nativeType":"string"}},
            {"name":"GET_HASH_KEY","hash":"0xD24D37CC275948CC","arguments":[
                {"argName":"string","name":"charPtr","nativeType":"string"}],
             "returns":{"name":"Hash","nativeType":"int"}},
            {"name":"REGISTER_COMMAND","hash":"0x5FA79B0F","arguments":[
                {"argName":"commandName","name":"charPtr","nativeType":"string"},
                {"argName":"handler","name":"func","nativeType":"func"},
                {"argName":"restricted","name":"BOOL","nativeType":"bool"}]},
            {"name":"GET_PED_EYE_COLOR","hash":"0xA47B860F","arguments":[
                {"argName":"ped","name":"Ped","nativeType":"int"}],
             "returns":{"name":"int","nativeType":"int"}},
            {"name":"_GET_PED_EYE_COLOR","hash":"0x76BBA2CEE66D47E9","arguments":[
                {"argName":"ped","name":"Ped","nativeType":"int"}],
             "returns":{"name":"int","nativeType":"int"}}
            ]}"#,
        );
        assert!(check_unique(&doc).is_err());
        resolve_collisions(&mut doc);
        let code = generate_client(&doc).unwrap();

        // A vector result in the out area.
        assert!(
            code.contains("n_3fef770d40960d5a = \"3fef770d40960d5a:ii>V\" (i32, i32, *mut u32);")
        );
        assert!(code.contains(
            "unsafe { ffi::n_3fef770d40960d5a(entity.to_handle(), i32::from(alive), out_area.as_mut_ptr()) };"
        ));
        assert!(code.contains("Ok(typed_vector(&out_area, 0))"));

        // An out-parameter after the parameters, read from the out area.
        assert!(code
            .contains("\"c906a7dab05c8d2b:fffFi>i\" (f32, f32, f32, f32, i32, *mut u32) -> i32;"));
        assert!(code.contains("Ok((ret_value != 0, f32::from_bits(out_area[0])))"));

        // A string result written to the stack, or to the return buffer.
        assert!(code.contains("\"6d0de6a7b5da71f8:i>s\" (i32, *mut u8, i32) -> i32;"));
        assert!(code.contains("Ok(typed_text(ret_value, &text_area))"));

        // Computed in Rust: no import.
        assert!(code.contains("Ok(crate::native::lua_hash_key(string.as_deref()) as u32)"));
        assert!(!code.contains("d24d37cc275948cc:"));

        // A function reference goes through NativeCall.
        assert!(code.contains("pub fn try_register_command("));
        assert!(code.contains(".invoke(0x5FA79B0F, ResultKind::Void)?;"));

        // The plain name stays with the native that has it.
        assert!(code.contains("pub fn get_ped_eye_color(ped: impl EntityArg) -> i32 {"));
        assert!(code.contains("pub fn n_0x76bba2cee66d47e9(ped: impl EntityArg) -> i32 {"));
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
        assert!(code.contains("/// `RegisterCommand` in Lua: see its [documentation](https://docs.fivem.net/natives/?_0x5FA79B0F).\n"));
        assert!(!code.contains("Registers a command"));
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

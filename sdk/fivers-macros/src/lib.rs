//! Attribute macros of the fivers SDK, used through `fivers`:
//!
//! ```ignore
//! use fivers::prelude::*;
//!
//! #[fivers::main]
//! fn main() {
//!     println!("started");
//! }
//!
//! #[fivers::event("playerJoining")]
//! fn joining(old_id: String) {
//!     println!("{:?} joined (was {old_id})", events::source());
//! }
//!
//! #[fivers::export]
//! fn add(a: i32, b: i32) -> i32 {
//!     a + b
//! }
//!
//! #[fivers::command("hello", restricted = false)]
//! async fn hello(source: i32, args: Vec<String>) {
//!     wait(1000).await;
//!     println!("{source} said hello with {args:?}");
//! }
//! ```
//!
//! Each attribute keeps the function as it is and adds a constructor, which
//! the host runs before the script starts (`_initialize` in wasm). The
//! constructor records a registration; when the script starts, the event
//! handlers, exports and commands are registered, and then `main` runs.
//!
//! The functions are free functions without generic parameters. An `async`
//! function becomes an async handler.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::{parse_macro_input, Error, FnArg, ItemFn, LitBool, LitStr, Token};

/// The arguments of an attribute: an optional name, then `key = value`
/// options.
#[derive(Default)]
struct Args {
    name: Option<LitStr>,
    restricted: Option<LitBool>,
}

impl Parse for Args {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut args = Args::default();
        if input.peek(LitStr) {
            args.name = Some(input.parse()?);
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        while !input.is_empty() {
            let key: syn::Ident = input.call(syn::Ident::parse_any)?;
            input.parse::<Token![=]>()?;
            match key.to_string().as_str() {
                "name" if args.name.is_none() => args.name = Some(input.parse()?),
                "restricted" if args.restricted.is_none() => args.restricted = Some(input.parse()?),
                "name" | "restricted" => {
                    return Err(Error::new(key.span(), format!("`{key}` is given twice")))
                }
                _ => return Err(Error::new(key.span(), format!("unknown option `{key}`"))),
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(args)
    }
}

/// What each attribute accepts.
struct Rules {
    attribute: &'static str,
    name_required: bool,
    restricted: bool,
}

impl Args {
    fn check(&self, rules: &Rules) -> syn::Result<()> {
        if rules.name_required && self.name.is_none() {
            return Err(Error::new(
                Span::call_site(),
                format!(
                    "#[{}] needs the event name: #[{}(\"name\")]",
                    rules.attribute, rules.attribute
                ),
            ));
        }
        if let (Some(restricted), false) = (&self.restricted, rules.restricted) {
            return Err(Error::new(
                restricted.span(),
                format!("#[{}] has no `restricted` option", rules.attribute),
            ));
        }
        if let Some(name) = &self.name {
            if name.value().is_empty() {
                return Err(Error::new(name.span(), "the name is empty"));
            }
        }
        Ok(())
    }

    /// The name given, or the name of the function.
    fn name_or(&self, item: &ItemFn) -> LitStr {
        self.name.clone().unwrap_or_else(|| {
            let ident = &item.sig.ident;
            LitStr::new(&ident.unraw().to_string(), ident.span())
        })
    }
}

/// Refuses what cannot become a handler.
fn check_fn(item: &ItemFn, attribute: &str) -> syn::Result<()> {
    let sig = &item.sig;
    if !sig.generics.params.is_empty() {
        return Err(Error::new(
            sig.generics.span(),
            format!("#[{attribute}] functions cannot have generic parameters"),
        ));
    }
    if let Some(receiver) = sig
        .inputs
        .iter()
        .find(|arg| matches!(arg, FnArg::Receiver(_)))
    {
        return Err(Error::new(
            receiver.span(),
            format!("#[{attribute}] takes a free function, not a method"),
        ));
    }
    if let Some(variadic) = &sig.variadic {
        return Err(Error::new(
            variadic.span(),
            format!("#[{attribute}] functions cannot be variadic"),
        ));
    }
    if let Some(unsafety) = &sig.unsafety {
        return Err(Error::new(
            unsafety.span(),
            format!("#[{attribute}] functions cannot be unsafe"),
        ));
    }
    Ok(())
}

/// The function, followed by the constructor that registers `body` (a
/// function body) as a registration of `kind` (`Item` or `Main`).
fn with_constructor(item: &ItemFn, kind: &str, body: Tokens) -> Tokens {
    let kind = syn::Ident::new(kind, Span::call_site());
    quote! {
        #item

        const _: () = {
            fn __fivers_register() {
                #body
            }

            // Run by the C runtime before the script starts: `_initialize`
            // in wasm, the loader on the targets of unit tests.
            #[used]
            #[cfg_attr(
                any(
                    target_family = "wasm",
                    target_os = "linux",
                    target_os = "android",
                    target_os = "freebsd",
                    target_os = "netbsd",
                    target_os = "openbsd",
                    target_os = "dragonfly",
                    target_os = "illumos",
                ),
                unsafe(link_section = ".init_array")
            )]
            #[cfg_attr(target_os = "windows", unsafe(link_section = ".CRT$XCU"))]
            #[cfg_attr(target_vendor = "apple", unsafe(link_section = "__DATA,__mod_init_func"))]
            static __FIVERS_CONSTRUCTOR: extern "C" fn() = {
                extern "C" fn __fivers_constructor() {
                    ::fivers::__private::register(
                        ::fivers::__private::Registration::#kind(__fivers_register),
                    );
                }
                __fivers_constructor
            };
        };
    }
}

fn expand(
    attr: TokenStream,
    item: TokenStream,
    rules: Rules,
    body: impl FnOnce(&Args, &ItemFn) -> syn::Result<(&'static str, Tokens)>,
) -> TokenStream {
    let item = parse_macro_input!(item as ItemFn);
    let args = parse_macro_input!(attr as Args);
    let result = args
        .check(&rules)
        .and_then(|()| check_fn(&item, rules.attribute))
        .and_then(|()| body(&args, &item));
    match result {
        Ok((kind, body)) => with_constructor(&item, kind, body).into(),
        Err(err) => {
            // The function is kept, so its own errors are reported too.
            let err = err.to_compile_error();
            quote!(#item #err).into()
        }
    }
}

/// Marks the function that starts the script, run once the event handlers,
/// exports and commands of the attributes are registered. It takes no
/// parameters and returns `()` or a `Result<(), E>` whose error is printed
/// as a script error. An `async` main runs as a task.
///
/// ```ignore
/// #[fivers::main]
/// async fn main() -> fivers::Result<()> {
///     fivers::wait(1000).await;
///     fivers::events::trigger_event("ready", &())
/// }
/// ```
#[proc_macro_attribute]
pub fn main(attr: TokenStream, item: TokenStream) -> TokenStream {
    if !attr.is_empty() {
        let attr = Tokens::from(attr);
        return Error::new(attr.span(), "#[main] takes no arguments")
            .to_compile_error()
            .into();
    }
    let rules = Rules {
        attribute: "main",
        name_required: false,
        restricted: false,
    };
    expand(TokenStream::new(), item, rules, |_, item| {
        if let Some(input) = item.sig.inputs.first() {
            return Err(Error::new(input.span(), "#[main] takes no parameters"));
        }
        let ident = &item.sig.ident;
        let span = item.sig.span();
        let body = if item.sig.asyncness.is_some() {
            quote_spanned! {span=>
                // The task runs on its own; its handle is not needed.
                ::core::mem::drop(::fivers::spawn_now(async {
                    ::fivers::__private::report("main", #ident().await);
                }));
            }
        } else {
            quote_spanned! {span=>
                ::fivers::__private::report("main", #ident());
            }
        };
        Ok(("Main", body))
    })
}

/// Handles an event, like `AddEventHandler(name, fn)`. The parameters are
/// decoded from the arguments of the event, as with `fivers::events::on`;
/// `fivers::events::source()` tells who sent it. The function returns `()`
/// or a `Result<(), E>` whose error is printed as a script error. An `async`
/// handler runs as a task.
///
/// ```ignore
/// #[fivers::event("onResourceStart")]
/// fn resource_started(name: String) {
///     println!("{name} started");
/// }
/// ```
#[proc_macro_attribute]
pub fn event(attr: TokenStream, item: TokenStream) -> TokenStream {
    handler(attr, item, "event", quote!(on), quote!(on_async))
}

/// Handles an event that clients may send, like `RegisterNetEvent(name)`
/// and `AddEventHandler(name, fn)`. See [`macro@event`].
///
/// ```ignore
/// #[fivers::net_event("shop:buy")]
/// fn buy(item: String, count: u32) {
///     let player = fivers::events::source();
///     println!("{player:?} buys {count} {item}");
/// }
/// ```
#[proc_macro_attribute]
pub fn net_event(attr: TokenStream, item: TokenStream) -> TokenStream {
    handler(
        attr,
        item,
        "net_event",
        quote!(on_net),
        quote!(on_net_async),
    )
}

fn handler(
    attr: TokenStream,
    item: TokenStream,
    attribute: &'static str,
    sync: Tokens,
    asynchronous: Tokens,
) -> TokenStream {
    let rules = Rules {
        attribute,
        name_required: true,
        restricted: false,
    };
    expand(attr, item, rules, |args, item| {
        let ident = &item.sig.ident;
        let name = args.name_or(item);
        let register = if item.sig.asyncness.is_some() {
            asynchronous
        } else {
            sync
        };
        let span = item.sig.span();
        Ok((
            "Item",
            quote_spanned! {span=>
                let _ = ::fivers::events::#register(#name, #ident);
            },
        ))
    })
}

/// Exports the function, like `exports('name', fn)`, under its own name or
/// the name given. Its parameters are decoded from the arguments of the
/// caller and its return value is given back.
///
/// ```ignore
/// #[fivers::export]
/// fn add(a: i32, b: i32) -> i32 {
///     a + b
/// }
///
/// #[fivers::export("getPlayers")]
/// async fn players() -> Vec<String> {
///     Vec::new()
/// }
/// ```
#[proc_macro_attribute]
pub fn export(attr: TokenStream, item: TokenStream) -> TokenStream {
    let rules = Rules {
        attribute: "export",
        name_required: false,
        restricted: false,
    };
    expand(attr, item, rules, |args, item| {
        let ident = &item.sig.ident;
        let name = args.name_or(item);
        let register = if item.sig.asyncness.is_some() {
            quote!(export_async)
        } else {
            quote!(export)
        };
        let span = item.sig.span();
        Ok((
            "Item",
            quote_spanned! {span=>
                let _ = ::fivers::exports::#register(#name, #ident);
            },
        ))
    })
}

/// Registers a command, like `RegisterCommand(name, fn, restricted)`, under
/// the function's name or the name given. The function takes the first of
/// `source: i32`, `args: Vec<String>` and `raw: String`. A `restricted`
/// command (the default is `false`) needs the `command.<name>` ace. A failed
/// registration is printed as a script error.
///
/// ```ignore
/// #[fivers::command("car", restricted = true)]
/// fn car(source: i32, args: Vec<String>) {
///     println!("{source} wants a {}", args.first().map_or("car", String::as_str));
/// }
/// ```
#[proc_macro_attribute]
pub fn command(attr: TokenStream, item: TokenStream) -> TokenStream {
    let rules = Rules {
        attribute: "command",
        name_required: false,
        restricted: true,
    };
    expand(attr, item, rules, |args, item| {
        let ident = &item.sig.ident;
        let name = args.name_or(item);
        let context = LitStr::new(&format!("command {}", name.value()), name.span());
        let restricted = args
            .restricted
            .clone()
            .unwrap_or_else(|| LitBool::new(false, Span::call_site()));
        let register = if item.sig.asyncness.is_some() {
            quote!(register_command_async)
        } else {
            quote!(register_command)
        };
        let span = item.sig.span();
        Ok((
            "Item",
            quote_spanned! {span=>
                ::fivers::__private::report(
                    #context,
                    ::fivers::commands::#register(#name, #restricted, #ident).map(drop),
                );
            },
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> syn::Result<Args> {
        syn::parse_str(text)
    }

    fn error(text: &str) -> String {
        match args(text) {
            Ok(_) => panic!("{text} parsed"),
            Err(err) => err.to_string(),
        }
    }

    const EVENT: Rules = Rules {
        attribute: "event",
        name_required: true,
        restricted: false,
    };
    const COMMAND: Rules = Rules {
        attribute: "command",
        name_required: false,
        restricted: true,
    };

    #[test]
    fn parses_arguments() {
        let parsed = args("").unwrap();
        assert!(parsed.name.is_none() && parsed.restricted.is_none());

        let parsed = args(r#""shop:buy""#).unwrap();
        assert_eq!(parsed.name.unwrap().value(), "shop:buy");

        let parsed = args(r#""car", restricted = true,"#).unwrap();
        assert_eq!(parsed.name.unwrap().value(), "car");
        assert!(parsed.restricted.unwrap().value);

        let parsed = args(r#"restricted = false, name = "x""#).unwrap();
        assert_eq!(parsed.name.unwrap().value(), "x");
        assert!(!parsed.restricted.unwrap().value);

        assert_eq!(error("color = 1"), "unknown option `color`");
        assert_eq!(error(r#""a", name = "b""#), "`name` is given twice");
        assert_eq!(
            error("restricted = true, restricted = false"),
            "`restricted` is given twice"
        );
        assert!(args("restricted = 1").is_err());
        assert!(args(r#""a" "b""#).is_err());
    }

    #[test]
    fn checks_arguments() {
        let check = |text: &str, rules: &Rules| args(text).unwrap().check(rules);

        assert!(check(r#""e""#, &EVENT).is_ok());
        assert_eq!(
            check("", &EVENT).unwrap_err().to_string(),
            "#[event] needs the event name: #[event(\"name\")]"
        );
        assert_eq!(
            check(r#""e", restricted = true"#, &EVENT)
                .unwrap_err()
                .to_string(),
            "#[event] has no `restricted` option"
        );
        assert_eq!(
            check(r#""""#, &COMMAND).unwrap_err().to_string(),
            "the name is empty"
        );
        assert!(check("restricted = true", &COMMAND).is_ok());
    }

    #[test]
    fn names_default_to_the_function() {
        let item: ItemFn = syn::parse_str("fn r#type() {}").unwrap();
        assert_eq!(args("").unwrap().name_or(&item).value(), "type");
        assert_eq!(args(r#""t""#).unwrap().name_or(&item).value(), "t");
    }

    #[test]
    fn checks_functions() {
        let check = |text: &str| {
            let item: ItemFn = syn::parse_str(text).unwrap();
            check_fn(&item, "event").map_err(|err| err.to_string())
        };
        assert!(check("fn f(a: i32) {}").is_ok());
        assert!(check("async fn f() -> Result<(), String> { Ok(()) }").is_ok());
        assert_eq!(
            check("fn f<T>(a: T) {}").unwrap_err(),
            "#[event] functions cannot have generic parameters"
        );
        assert_eq!(
            check("unsafe fn f() {}").unwrap_err(),
            "#[event] functions cannot be unsafe"
        );
    }

    #[test]
    fn registers_from_a_constructor() {
        let item: ItemFn = syn::parse_str("fn f() {}").unwrap();
        let code = with_constructor(&item, "Item", quote!(f();)).to_string();
        for part in [
            "fn f ()",
            "fn __fivers_register () { f () ; }",
            "link_section = \".init_array\"",
            "link_section = \".CRT$XCU\"",
            "Registration :: Item (__fivers_register)",
        ] {
            assert!(code.contains(part), "{part} not in {code}");
        }
    }
}

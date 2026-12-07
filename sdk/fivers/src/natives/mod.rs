//! Typed wrappers of the natives, with the parameters and results of the Lua
//! functions.
//!
//! The modules are written by `native-gen` (tools/native-gen) from the
//! Cfx.re native declarations. Each native has a function named after the
//! native in snake case, which panics if the native fails as Lua raises an
//! error, and a `try_` function that returns the error:
//!
//! ```ignore
//! use fivers::natives::server::*;
//!
//! let name = get_player_name("1");
//! let ped = get_player_ped("1");
//! let coords = get_entity_coords(ped);
//! let health = try_get_entity_health(ped)?;
//! ```
//!
//! The rules are those of the Lua functions:
//!
//! - Pointer arguments are not parameters: their values come after the
//!   result, in a tuple. A native whose only pointer is its last argument,
//!   an `int*` or a `float*`, takes its initial value as a parameter.
//! - `Hash` parameters take a number or a name, hashed like `GetHashKey`.
//! - String parameters take text, a number (as text, `0` as nil) or `None`.
//! - `func` parameters take a [`Callback`](crate::Callback) or a
//!   [`FuncRef`](crate::FuncRef); `object` parameters take any value that
//!   serializes, and `object` results are read into the type asked for.
//!
//! Natives that are not wrapped can be called with
//! [`NativeCall`](crate::native::NativeCall).

#[cfg(any(feature = "server", feature = "client"))]
use crate::error::Result;

/// The value of a native call, or a panic with the error.
#[cfg(any(feature = "server", feature = "client"))]
#[track_caller]
pub(crate) fn ok<T>(result: Result<T>) -> T {
    match result {
        Ok(value) => value,
        Err(err) => panic!("{err}"),
    }
}

/// The natives of the server (the `server` API set).
#[cfg(feature = "server")]
#[rustfmt::skip]
pub mod server;

/// The natives of the game client (the `client` API set), for client
/// scripts: typed imports of the client bridge. Each one adds to the module
/// only when the script uses it.
#[cfg(feature = "client")]
#[rustfmt::skip]
pub mod client;

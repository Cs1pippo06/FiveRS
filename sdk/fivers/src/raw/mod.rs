//! The natives under their Lua names, for code ported from Lua and to
//! follow the FiveM documentation as it is:
//!
//! ```ignore
//! use fivers::raw::*;
//!
//! let ped = GetPlayerPed(source);
//! let coords = GetEntityCoords(ped);
//! SetEntityHeading(ped, 90.0);
//! ```
//!
//! Each name is the function of [`natives`](crate::natives) under the
//! PascalCase name of the Lua runtime, with its parameters and results: it
//! panics if the native fails, as Lua raises an error. The `try_` functions
//! that return the error are in [`natives`](crate::natives), and the types
//! of the crate, such as [`Vehicle`](crate::Vehicle) and
//! [`Player`](crate::Player), give the common natives as methods.

/// The natives of the server (the `server` API set).
#[cfg(feature = "server")]
#[rustfmt::skip]
mod server;
#[cfg(feature = "server")]
pub use server::*;

/// The natives of the game client under their Lua names, for client
/// scripts: `use fivers::raw::client::*;`. They are not at the top of
/// `raw`, where the server natives are, as the two sets share many names.
#[cfg(feature = "client")]
#[rustfmt::skip]
pub mod client;

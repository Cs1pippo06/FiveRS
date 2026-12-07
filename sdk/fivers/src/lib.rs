//! The SDK for FiveRS scripts: Rust compiled to WebAssembly and run by the
//! FiveRS runtime of FXServer.
//!
//! It gives scripts what the Lua runtime gives Lua scripts, with the same
//! semantics, so they work together with Lua and JS resources:
//!
//! - [`events`]: `AddEventHandler`, `RegisterNetEvent`, `TriggerEvent` and
//!   the client events of the server.
//! - [`refs`]: function references, [`Callback`] and [`FuncRef`].
//! - [`exports`]: the `exports` of resources.
//! - [`commands`]: console and chat commands, `RegisterCommand`.
//! - [`executor`]: async tasks, `wait` and timers driven by the game ticks.
//! - [`natives`]: typed wrappers of the natives, as the Lua functions.
//! - [`raw`]: the same natives under their Lua names, `GetPlayerName`.
//! - [`entity`] and [`player`]: typed handles, [`Vehicle`], [`Ped`],
//!   [`Player`] and the others, with the common natives as methods.
//! - [`native`]: calls to natives that have no wrapper.
//! - [`kvp`]: the keys of the resource KVP.
//! - [`state`]: state bags, `GlobalState` and the state of players and
//!   entities.
//! - [`msgpack`] and [`types`]: the data that crosses runtimes.
//! - [`logger`]: the macros of [`log`] print to the console.
//!
//! The attribute macros [`main`], [`event`], [`net_event`], [`export`] and
//! [`command`] register functions when the script starts:
//!
//! ```ignore
//! use fivers::prelude::*;
//!
//! #[fivers::main]
//! fn main() {
//!     println!("started");
//! }
//!
//! #[fivers::net_event("shop:buy")]
//! fn buy(item: String, count: u32) {
//!     println!("{:?} buys {count} {item}", events::source());
//! }
//!
//! #[fivers::export]
//! fn add(a: i32, b: i32) -> i32 {
//!     a + b
//! }
//! ```
//!
//! A script is a `cdylib` for `wasm32-wasip1`. Off wasm, as in unit tests,
//! there is no host: natives fail with [`Error::Abi`] and events and
//! function references stay in the script.

// The script's standard output goes to the server console line by line, so
// lines are written with `\n` in the format string.
#![allow(clippy::print_with_newline)]

// The macros name `::fivers`, also in the tests of this crate.
extern crate self as fivers;

pub mod args;
pub mod commands;
#[cfg(feature = "server")]
pub mod entity;
pub mod error;
pub mod events;
pub mod executor;
pub mod exports;
// Off wasm there are no host exports to call into it.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod guest;
pub mod handler;
pub mod kvp;
#[cfg(feature = "log")]
pub mod logger;
pub mod msgpack;
pub mod native;
pub mod natives;
pub mod net;
#[cfg(feature = "server")]
pub mod player;
pub mod raw;
pub mod refs;
#[cfg(feature = "server")]
pub mod state;
pub mod time;
pub mod types;

/// The `log` crate, so scripts log without depending on it:
/// `fivers::log::info!("...")`.
#[cfg(feature = "log")]
pub use log;

#[cfg(feature = "macros")]
pub use fivers_macros::{command, event, export, main, net_event};

pub use args::{joaat, EntityArg, FuncArg, HashArg, StrArg};
#[cfg(feature = "server")]
pub use entity::{Entity, EntityKind, Object, Ped, Vehicle};
pub use error::{Error, Result};
pub use events::{EventHandler, Source};
pub use executor::{next_tick, now, set_timeout, spawn, spawn_now, wait, JoinHandle};
pub use handler::Ret;
pub use msgpack::Value;
#[cfg(feature = "server")]
pub use player::Player;
pub use refs::{Callback, CallbackHold, FuncRef};
#[cfg(feature = "server")]
pub use state::StateBag;
pub use types::{quat, vector2, vector3, vector4, Quaternion, Vector2, Vector3, Vector4};

/// Starts the script off wasm, as the host does when the resource starts:
/// the functions of the attribute macros are registered, then the
/// `#[fivers::main]` function runs. It runs once per thread, so each unit
/// test has its own handlers. For unit tests of scripts.
#[cfg(not(target_arch = "wasm32"))]
pub fn start_for_tests() {
    guest::enter(guest::start);
}

/// Whether the script runs on the server (`IS_DUPLICITY_VERSION`), and not
/// on a game client through the client bridge. Asked once.
pub fn is_server() -> bool {
    thread_local! {
        static IS_SERVER: std::cell::OnceCell<bool> = const { std::cell::OnceCell::new() };
    }

    IS_SERVER.with(|cell| {
        *cell.get_or_init(|| {
            const IS_DUPLICITY_VERSION: u64 = 0xcf24c52e;
            native::NativeCall::new()
                .invoke(IS_DUPLICITY_VERSION, native::ResultKind::Int)
                .map_or(true, |results| results.int(0) != 0)
        })
    })
}

/// Items used by the attribute macros. Not part of the API.
#[doc(hidden)]
pub mod __private {
    pub use crate::guest::{register, report, start, Registration};
}

/// The usual imports of a script: `use fivers::prelude::*;`.
pub mod prelude {
    pub use crate::{commands, events, executor, exports};
    pub use crate::{
        joaat, next_tick, quat, set_timeout, spawn, spawn_now, vector2, vector3, vector4, wait,
    };
    #[cfg(feature = "server")]
    pub use crate::{state, Entity, Object, Ped, Player, StateBag, Vehicle};
    pub use crate::{
        Callback, Error, EventHandler, FuncRef, JoinHandle, Quaternion, Result, Ret, Source, Value,
        Vector2, Vector3, Vector4,
    };
}

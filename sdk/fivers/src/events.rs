//! Events, with the semantics of the Lua runtime's `AddEventHandler`,
//! `RegisterNetEvent` and `TriggerEvent`.
//!
//! Handlers are called in the order they were added, each one with the
//! decoded argument list of the event. A handler of a network event only runs
//! if the event was registered with [`on_net`] or [`register_net_event`];
//! otherwise the host prints `event NAME was not safe for net`, as Lua does.
//!
//! ```ignore
//! use fivers::prelude::*;
//!
//! events::on_net("chat:say", |text: String| {
//!     println!("player {:?} says {text}", events::source().player());
//! });
//! events::trigger_event("chat:said", &("hello",))?;
//! ```

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::future::Future;
use std::rc::Rc;

use serde::{Serialize, Serializer};

use crate::args::StrArg;
use crate::error::Result;
use crate::executor::spawn_now;
use crate::handler::Handler;
use crate::msgpack::{self, Value};
use crate::native::{NativeCall, ResultKind};
use crate::refs::print_script_error;

const REGISTER_RESOURCE_AS_EVENT_HANDLER: u64 = 0xd233a168;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const TRIGGER_EVENT_INTERNAL: u64 = 0x91310870;
const CANCEL_EVENT: u64 = 0xfa29d35d;
const WAS_EVENT_CANCELED: u64 = 0x58382a19;
const TRIGGER_SERVER_EVENT_INTERNAL: u64 = 0x7fdd1128;
#[cfg(feature = "server")]
const TRIGGER_CLIENT_EVENT_INTERNAL: u64 = 0x2f7a49e6;
#[cfg(feature = "server")]
const TRIGGER_LATENT_CLIENT_EVENT_INTERNAL: u64 = 0x70b35890;

/// Event that never becomes safe for the network, as in the Lua runtime.
const COMMAND_FALLBACK: &str = "__cfx_internal:commandFallback";

type EventFn = Rc<dyn Fn(Vec<Value>) -> std::result::Result<(), String>>;

#[derive(Default)]
struct EventEntry {
    safe_for_net: bool,
    handlers: BTreeMap<i32, EventFn>,
}

struct EventTable {
    key: i32,
    entries: HashMap<String, EventEntry>,
}

thread_local! {
    static EVENTS: RefCell<EventTable> = RefCell::new(EventTable {
        key: 10,
        entries: HashMap::new(),
    });
    static SOURCE: RefCell<Source> = const { RefCell::new(Source::None) };
}

// --- results of handlers -------------------------------------------------------

/// What an event handler returns: nothing, or a `Result` whose error is
/// printed as a script error.
pub trait EventResult {
    /// The error message, if the handler failed.
    fn into_event_result(self) -> std::result::Result<(), String>;
}

impl EventResult for () {
    fn into_event_result(self) -> std::result::Result<(), String> {
        Ok(())
    }
}

impl<E: fmt::Display> EventResult for std::result::Result<(), E> {
    fn into_event_result(self) -> std::result::Result<(), String> {
        self.map_err(|e| e.to_string())
    }
}

// --- the source of an event ----------------------------------------------------

/// Who triggered the event being handled, the `source` global of Lua.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Source {
    /// A local event, or no event is being handled.
    #[default]
    None,
    /// A network event sent by this player (on the client: by the server,
    /// whose id is 65535).
    Player(i32),
    /// Any other source string the host gave.
    Other(String),
}

impl Source {
    /// The player id of a network event.
    pub fn player(&self) -> Option<i32> {
        match self {
            Source::Player(id) => Some(*id),
            _ => None,
        }
    }

    /// Whether the event came from the network.
    pub fn is_remote(&self) -> bool {
        matches!(self, Source::Player(_))
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Source::None => Ok(()),
            Source::Player(id) => write!(f, "{id}"),
            Source::Other(text) => f.write_str(text),
        }
    }
}

impl Serialize for Source {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        match self {
            Source::None => serializer.serialize_unit(),
            Source::Player(id) => serializer.serialize_i32(*id),
            Source::Other(text) => serializer.serialize_str(text),
        }
    }
}

impl StrArg for Source {
    fn to_str_arg(&self) -> Option<std::borrow::Cow<'_, str>> {
        match self {
            Source::None => None,
            Source::Player(id) => Some(id.to_string().into()),
            Source::Other(text) => Some(text.as_str().into()),
        }
    }
}

/// The source of the event being handled. An async handler must read it
/// before its first `.await`: afterwards it is the source of whatever event
/// runs at that time, as with `source` in a Lua thread.
pub fn source() -> Source {
    SOURCE.with(|source| source.borrow().clone())
}

fn replace_source(source: Source) -> Source {
    SOURCE.with(|current| current.replace(source))
}

// --- handlers ------------------------------------------------------------------

/// A registered handler, to remove it later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventHandler {
    key: i32,
    name: String,
}

impl EventHandler {
    /// Name of the event.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Removes the handler, like `RemoveEventHandler`.
    pub fn remove(&self) {
        remove_event_handler(self);
    }
}

fn add(name: &str, func: EventFn) -> EventHandler {
    let key = EVENTS.with(|events| {
        let mut events = events.borrow_mut();
        events.key += 1;
        let key = events.key;
        events
            .entries
            .entry(name.to_owned())
            .or_default()
            .handlers
            .insert(key, func);
        key
    });

    // Every time, as Lua does: the host deduplicates.
    let _ = NativeCall::new()
        .str(name)
        .invoke(REGISTER_RESOURCE_AS_EVENT_HANDLER, ResultKind::Void);

    EventHandler {
        key,
        name: name.to_owned(),
    }
}

/// Adds a handler for an event triggered by this side of the game (or from
/// the network, if the event is also registered as a network event), like
/// `AddEventHandler`. Its parameters are decoded from the event arguments.
#[doc(alias = "AddEventHandler")]
pub fn on<Args, R, H>(name: &str, handler: H) -> EventHandler
where
    H: Handler<Args, R>,
    R: EventResult,
{
    add(
        name,
        Rc::new(move |args| {
            handler
                .call(args)
                .map_err(|e| e.to_string())?
                .into_event_result()
        }),
    )
}

/// Adds an async handler. It runs at once until it first waits, then
/// continues as a task; an error it returns is printed when it ends.
#[doc(alias = "AddEventHandler")]
pub fn on_async<Args, Fut, H>(name: &str, handler: H) -> EventHandler
where
    H: Handler<Args, Fut>,
    Fut: Future + 'static,
    Fut::Output: EventResult,
{
    let event = name.to_owned();

    add(
        name,
        Rc::new(move |args| {
            let future = handler.call(args).map_err(|e| e.to_string())?;
            let event = event.clone();

            spawn_now(async move {
                if let Err(message) = future.await.into_event_result() {
                    print_script_error(&format!("event {event}: {message}"));
                }
            });
            Ok(())
        }),
    )
}

/// Allows an event to be triggered from the network, like
/// `RegisterNetEvent` without a callback.
#[doc(alias = "RegisterNetEvent", alias = "RegisterServerEvent")]
pub fn register_net_event(name: &str) {
    if name == COMMAND_FALLBACK {
        return;
    }

    EVENTS.with(|events| {
        events
            .borrow_mut()
            .entries
            .entry(name.to_owned())
            .or_default()
            .safe_for_net = true;
    });
}

/// Registers a network event and adds a handler, like `RegisterNetEvent`
/// with a callback. [`source`] gives the sender.
#[doc(alias = "RegisterNetEvent", alias = "RegisterServerEvent")]
pub fn on_net<Args, R, H>(name: &str, handler: H) -> EventHandler
where
    H: Handler<Args, R>,
    R: EventResult,
{
    register_net_event(name);
    on(name, handler)
}

/// Registers a network event and adds an async handler.
#[doc(alias = "RegisterNetEvent", alias = "RegisterServerEvent")]
pub fn on_net_async<Args, Fut, H>(name: &str, handler: H) -> EventHandler
where
    H: Handler<Args, Fut>,
    Fut: Future + 'static,
    Fut::Output: EventResult,
{
    register_net_event(name);
    on_async(name, handler)
}

/// Removes a handler, like `RemoveEventHandler`. The event stays registered
/// with the host and stays safe for the network.
#[doc(alias = "RemoveEventHandler")]
pub fn remove_event_handler(handler: &EventHandler) {
    let removed = EVENTS.with(|events| {
        events
            .borrow_mut()
            .entries
            .get_mut(&handler.name)
            .and_then(|entry| entry.handlers.remove(&handler.key))
    });
    drop(removed);
}

/// Number of handlers of an event.
pub fn handler_count(name: &str) -> usize {
    EVENTS.with(|events| {
        events
            .borrow()
            .entries
            .get(name)
            .map_or(0, |entry| entry.handlers.len())
    })
}

// --- dispatch ------------------------------------------------------------------

/// Parses the number after a source prefix as Lua's `tonumber` would, for
/// the integer ids the host sends.
fn parse_id(text: &str) -> Source {
    text.trim()
        .parse::<i32>()
        .map(Source::Player)
        .unwrap_or(Source::None)
}

/// The argument list of the payload, as `table.unpack(data)` sees it, or
/// `None` if the payload is not a table, in which case no handler runs.
fn event_args(data: Value) -> Option<Vec<Value>> {
    match data {
        Value::Nil => Some(Vec::new()),
        Value::Array(values) => Some(values),
        Value::Map(entries) => {
            // A Lua table with keys 1..n.
            let mut indexed: BTreeMap<u64, Value> = BTreeMap::new();
            for (key, value) in entries {
                if let Some(k) = key.as_u64() {
                    indexed.insert(k, value);
                }
            }
            let mut args = Vec::new();
            for (expected, (key, value)) in (1u64..).zip(indexed) {
                if key != expected {
                    break;
                }
                args.push(value);
            }
            Some(args)
        }
        _ => None,
    }
}

/// Runs the handlers of an event received from the host.
pub(crate) fn dispatch(name: &str, payload: &[u8], raw_source: &str) {
    let initial = if raw_source.is_empty() {
        Source::None
    } else {
        Source::Other(raw_source.to_owned())
    };
    let previous = replace_source(initial);

    run_handlers(name, payload, raw_source);

    replace_source(previous);
}

fn run_handlers(name: &str, payload: &[u8], raw_source: &str) {
    let data = if payload.is_empty() {
        Value::Nil
    } else {
        match msgpack::unpack::<Value>(payload) {
            Ok(data) => data,
            Err(error) => {
                print_script_error(&format!("event {name}: {error}"));
                return;
            }
        }
    };

    // Taken out of the table before any handler runs: a handler may add or
    // remove handlers.
    let (safe_for_net, handlers) = match EVENTS.with(|events| {
        events.borrow().entries.get(name).map(|entry| {
            (
                entry.safe_for_net,
                entry.handlers.values().cloned().collect::<Vec<_>>(),
            )
        })
    }) {
        Some(found) => found,
        None => return,
    };

    if let Some(id) = raw_source.strip_prefix("net") {
        if !safe_for_net {
            print!("event {name} was not safe for net\n");
            return;
        }
        replace_source(parse_id(id.strip_prefix(':').unwrap_or(id)));
    } else if cfg!(feature = "server") && raw_source.starts_with("internal-net") {
        replace_source(parse_id(raw_source.get(13..).unwrap_or("")));
    }

    let Some(args) = event_args(data) else {
        return;
    };

    for handler in handlers {
        if let Err(message) = handler(args.clone()) {
            print_script_error(&format!("event {name}: {message}"));
        }
    }
}

// --- triggering ----------------------------------------------------------------

/// Triggers an event on this side of the game, like `TriggerEvent`. The
/// handlers of this script run before it returns. `args` is a tuple of the
/// arguments, or a single value.
#[doc(alias = "TriggerEvent")]
pub fn trigger_event<A: Serialize + ?Sized>(name: &str, args: &A) -> Result<()> {
    let payload = msgpack::pack_args(args)?;

    // Outside the host, the handlers of this script run directly, so the
    // unit tests cover the whole path.
    #[cfg(not(target_arch = "wasm32"))]
    {
        dispatch(name, &payload, "");
        Ok(())
    }

    #[cfg(target_arch = "wasm32")]
    {
        NativeCall::new()
            .str(name)
            .bytes(&payload)
            .int(payload.len() as i64)
            .invoke(TRIGGER_EVENT_INTERNAL, ResultKind::Void)?;
        Ok(())
    }
}

/// Sends an event to a client, like `TriggerClientEvent`. `target` is a
/// player id, or `-1` for every player.
#[cfg(feature = "server")]
#[doc(alias = "TriggerClientEvent")]
pub fn trigger_client_event<A: Serialize + ?Sized>(
    name: &str,
    target: impl StrArg,
    args: &A,
) -> Result<()> {
    let payload = msgpack::pack_args(args)?;
    let target = target.to_str_arg();
    NativeCall::new()
        .str(name)
        .str_opt(target.as_deref())
        .bytes(&payload)
        .int(payload.len() as i64)
        .invoke(TRIGGER_CLIENT_EVENT_INTERNAL, ResultKind::Void)?;
    Ok(())
}

/// Sends an event to the server, like `TriggerServerEvent`. Only on a game
/// client, through the [client bridge](https://cs1pippo06.github.io/FiveRS/docs/client/bridge):
/// the native does not exist on the server, where the call does nothing.
#[doc(alias = "TriggerServerEvent")]
pub fn trigger_server_event<A: Serialize + ?Sized>(name: &str, args: &A) -> Result<()> {
    let payload = msgpack::pack_args(args)?;
    NativeCall::new()
        .str(name)
        .bytes(&payload)
        .int(payload.len() as i64)
        .invoke(TRIGGER_SERVER_EVENT_INTERNAL, ResultKind::Void)?;
    Ok(())
}

/// Sends an event to a client in the background, `bps` bytes per second at
/// most, like `TriggerLatentClientEvent`.
#[cfg(feature = "server")]
#[doc(alias = "TriggerLatentClientEvent")]
pub fn trigger_latent_client_event<A: Serialize + ?Sized>(
    name: &str,
    target: impl StrArg,
    bps: i32,
    args: &A,
) -> Result<()> {
    let payload = msgpack::pack_args(args)?;
    let target = target.to_str_arg();
    NativeCall::new()
        .str(name)
        .str_opt(target.as_deref())
        .bytes(&payload)
        .int(payload.len() as i64)
        .int(i64::from(bps))
        .invoke(TRIGGER_LATENT_CLIENT_EVENT_INTERNAL, ResultKind::Void)?;
    Ok(())
}

/// Cancels the event being handled, like `CancelEvent`.
#[doc(alias = "CancelEvent")]
pub fn cancel_event() {
    let _ = NativeCall::new().invoke(CANCEL_EVENT, ResultKind::Void);
}

/// Whether a handler cancelled the event, like `WasEventCanceled`.
#[doc(alias = "WasEventCanceled")]
pub fn was_event_canceled() -> bool {
    NativeCall::new()
        .invoke(WAS_EVENT_CANCELED, ResultKind::Int)
        .map(|results| results.bool(0))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn payload<A: Serialize>(args: &A) -> Vec<u8> {
        msgpack::pack_args(args).unwrap()
    }

    #[test]
    fn handlers_and_sources() {
        let seen = Rc::new(RefCell::new(Vec::new()));

        let s = seen.clone();
        let first = on("t:local", move |a: i32, b: Option<String>| {
            s.borrow_mut().push(format!("1:{a}:{b:?}:{}", source()));
        });
        let s = seen.clone();
        on(
            "t:local",
            move |a: i32| -> std::result::Result<(), String> {
                s.borrow_mut().push(format!("2:{a}"));
                Err("bad".into())
            },
        );
        assert_eq!(handler_count("t:local"), 2);

        dispatch("t:local", &payload(&(5, "x")), "");
        assert_eq!(*seen.borrow(), ["1:5:Some(\"x\"):", "2:5"]);
        assert_eq!(source(), Source::None);

        // Not safe for net: nothing runs.
        seen.borrow_mut().clear();
        dispatch("t:local", &payload(&(1,)), "net:3");
        assert!(seen.borrow().is_empty());

        // Once registered, the sender is the source.
        register_net_event("t:local");
        dispatch("t:local", &payload(&(1,)), "net:3");
        assert_eq!(*seen.borrow(), ["1:1:None:3", "2:1"]);

        first.remove();
        assert_eq!(handler_count("t:local"), 1);
        assert_eq!(first.name(), "t:local");
    }

    #[test]
    fn net_events() {
        let got = Rc::new(Cell::new(None));
        let g = got.clone();
        on_net("t:net", move || g.set(source().player()));

        dispatch("t:net", &[0x90], "net:12");
        assert_eq!(got.get(), Some(12));
        // A source of the server only, as in the Lua runtime.
        dispatch("t:net", &[], "internal-net:7");
        assert_eq!(got.get(), cfg!(feature = "server").then_some(7));
        dispatch("t:net", &[0x90], "");
        assert_eq!(got.get(), None);

        // The command fallback never becomes safe.
        register_net_event(COMMAND_FALLBACK);
        let g = got.clone();
        on(COMMAND_FALLBACK, move || g.set(Some(-1)));
        dispatch(COMMAND_FALLBACK, &[0x90], "net:1");
        assert_eq!(got.get(), None);
    }

    #[test]
    fn payload_shapes() {
        assert_eq!(event_args(Value::Nil), Some(vec![]));
        assert_eq!(event_args(Value::from(3)), None);
        let map = Value::Map(vec![
            (Value::from(2), Value::from("b")),
            (Value::from(1), Value::from("a")),
            (Value::from(4), Value::from("d")),
            (Value::from("k"), Value::from("v")),
        ]);
        assert_eq!(
            event_args(map),
            Some(vec![Value::from("a"), Value::from("b")])
        );

        let count = Rc::new(Cell::new(0));
        let c = count.clone();
        on("t:shape", move |_: Option<i32>| c.set(c.get() + 1));
        dispatch("t:shape", &[0x03], "");
        assert_eq!(count.get(), 0);
        dispatch("t:shape", &[0xC0], "");
        assert_eq!(count.get(), 1);
        // A bad payload or a decode error in a handler is printed, not fatal.
        dispatch("t:shape", &[0xC1], "");
        dispatch("t:shape", &payload(&("x",)), "");
        assert_eq!(count.get(), 1);
    }

    #[test]
    fn handlers_can_change_the_table() {
        let count = Rc::new(Cell::new(0));
        let c = count.clone();
        let slot: Rc<RefCell<Option<EventHandler>>> = Rc::new(RefCell::new(None));
        let s = slot.clone();
        let handler = on("t:once", move || {
            c.set(c.get() + 1);
            if let Some(h) = s.borrow_mut().take() {
                h.remove();
            }
            on("t:other", || ());
        });
        *slot.borrow_mut() = Some(handler);

        dispatch("t:once", &[0x90], "");
        dispatch("t:once", &[0x90], "");
        assert_eq!(count.get(), 1);
        assert_eq!(handler_count("t:other"), 1);
    }

    #[test]
    fn async_handlers() {
        use crate::executor::{tests::host_tick, wait};

        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        on_net_async("t:async", move |n: i32| {
            let l = l.clone();
            async move {
                let from = source();
                l.borrow_mut().push(format!("start {n} {from}"));
                wait(10).await;
                l.borrow_mut().push(format!("end {n} {from} {}", source()));
                if n < 0 {
                    return Err("negative");
                }
                Ok(())
            }
        });

        host_tick(0);
        dispatch("t:async", &payload(&(1,)), "net:4");
        dispatch("t:async", &payload(&(-1,)), "net:5");
        assert_eq!(*log.borrow(), ["start 1 4", "start -1 5"]);
        host_tick(20);
        host_tick(20);
        assert_eq!(
            *log.borrow(),
            ["start 1 4", "start -1 5", "end 1 4 ", "end -1 5 "]
        );
    }

    #[test]
    fn source_values() {
        assert_eq!(parse_id("15"), Source::Player(15));
        assert_eq!(parse_id("x"), Source::None);
        assert_eq!(Source::Player(3).to_str_arg().as_deref(), Some("3"));
        assert_eq!(Source::None.to_str_arg(), None);
        assert_eq!(
            msgpack::pack(&Source::Other("internal".into())).unwrap()[0],
            0xA8
        );
        assert_eq!(msgpack::pack(&Source::None).unwrap(), vec![0xC0]);
        assert!(Source::Player(1).is_remote());
    }
}

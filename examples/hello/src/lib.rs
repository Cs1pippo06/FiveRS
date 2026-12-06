//! A first FiveRS script: a command, a convar that changes what it says, the
//! resource lifecycle events and an export.
//!
//! ```text
//! hello Bob            -> Hello, Bob!
//! hello_set Ciao       -> the greeting is now "Ciao" (needs the ace command.hello_set)
//! hello Bob            -> Ciao, Bob!
//! ```
//!
//! From Lua: `exports['example-hello']:greet('Bob')`.

use std::cell::RefCell;

use fivers::natives::server as natives;
use fivers::prelude::*;
use serde::Serialize;

/// The convar that holds the greeting, `set hello_greeting "Hi"` in server.cfg.
const GREETING: &str = "hello_greeting";
const DEFAULT_GREETING: &str = "Hello";

thread_local! {
    // The host calls the convar listener through this callback, which stays
    // callable as long as it is alive: keep it for the life of the script.
    static LISTENER: RefCell<Option<Callback>> = const { RefCell::new(None) };
}

fn greeting() -> String {
    natives::get_convar(GREETING, DEFAULT_GREETING)
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| DEFAULT_GREETING.to_owned())
}

/// The message format of the default chat resource.
#[derive(Serialize)]
struct ChatMessage {
    args: [String; 2],
}

/// Prints a line where the command came from: the console, or the chat of
/// the player who ran it.
fn reply(source: i32, line: String) -> Result<()> {
    if source == 0 {
        println!("{line}");
        return Ok(());
    }
    let message = ChatMessage {
        args: ["hello".to_owned(), line],
    };
    events::trigger_client_event("chat:addMessage", source, &message)
}

fn line(greeting: &str, name: Option<String>) -> String {
    let name = name
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "world".to_owned());
    format!("{greeting}, {name}!")
}

/// `greet(name)`: the greeting for `name`, or for the world without one.
#[fivers::export]
fn greet(name: Option<String>) -> String {
    line(&greeting(), name)
}

/// `/hello [name]`, for everyone.
#[fivers::command("hello")]
fn hello(source: i32, args: Vec<String>) -> Result<()> {
    reply(source, greet(args.into_iter().next()))
}

/// `/hello_set <greeting>`: changes the greeting. Restricted, so it needs
/// `add_ace <principal> command.hello_set allow`.
#[fivers::command("hello_set", restricted = true)]
fn hello_set(source: i32, _args: Vec<String>, raw: String) -> Result<()> {
    // The raw line keeps the spaces of the greeting: "hello_set Good morning".
    let text = raw
        .split_once(' ')
        .map(|(_, rest)| rest.trim())
        .unwrap_or_default();
    if text.is_empty() {
        return reply(source, "usage: hello_set <greeting>".to_owned());
    }
    natives::set_convar(GREETING, text);
    Ok(())
}

#[fivers::event("onResourceStop")]
fn stopping(resource: String) {
    if Some(resource) == natives::get_current_resource_name() {
        fivers::log::info!("goodbye");
    }
}

#[fivers::main]
fn main() -> Result<()> {
    let name = natives::get_current_resource_name().unwrap_or_default();
    let version = natives::get_resource_metadata(name.as_str(), "version", 0)
        .unwrap_or_else(|| "unknown".to_owned());
    fivers::log::info!("{name} {version} started, greeting {:?}", greeting());

    // The convar can change from the console, from server.cfg or from
    // /hello_set. Every change is logged, and other resources can follow it
    // through the event.
    let listener = Callback::new(|convar: String| -> Result<()> {
        let text = greeting();
        fivers::log::info!("{convar} is now {text:?}");
        events::trigger_event("example-hello:greetingChanged", &(text,))
    });
    natives::add_convar_change_listener(GREETING, &listener);
    LISTENER.with(|slot| *slot.borrow_mut() = Some(listener));
    Ok(())
}

// The logic that needs no server is tested with plain `cargo test`.
#[cfg(test)]
mod tests {
    use super::line;

    #[test]
    fn the_line() {
        assert_eq!(line("Hello", Some("Bob".into())), "Hello, Bob!");
        assert_eq!(line("Hi", Some(String::new())), "Hi, world!");
        assert_eq!(line("Hi", None), "Hi, world!");
    }
}

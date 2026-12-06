//! Server announcements: other resources and players post messages, any
//! resource can veto one by cancelling an event, and the last messages are
//! kept for whoever asks.
//!
//! From Lua:
//!
//! ```lua
//! -- Post a message: false if a handler vetoed it.
//! local sent = exports['example-announcer']:post('Admin', 'restart in 5 minutes')
//!
//! -- Veto messages, like the banned words filter of this resource does.
//! AddEventHandler('example-announcer:message', function(author, text)
//!     if author == 'Spammer' then CancelEvent() end
//! end)
//!
//! -- Get every new message: the function is called until it fails or the
//! -- subscribing resource stops.
//! exports['example-announcer']:subscribe(function(author, text) print(author, text) end)
//!
//! -- The last 5 messages, through a function passed with the event.
//! TriggerEvent('example-announcer:recent', 5, function(messages) print(#messages) end)
//! ```
//!
//! Players send `example-announcer:say` from a client script, or use
//! `/announce <text>` with the ace `command.announce`.

use std::cell::RefCell;
use std::collections::VecDeque;

use fivers::natives::server as natives;
use fivers::prelude::*;
use serde::Serialize;

/// How many messages are kept.
const HISTORY: usize = 20;
const MAX_TEXT: usize = 150;
/// The convar with the banned words, separated by commas.
const BANNED: &str = "announcer_banned";
const DEFAULT_BANNED: &str = "spam";
/// The event triggered before a message is sent. Cancelling it stops the
/// message.
const MESSAGE_EVENT: &str = "example-announcer:message";

#[derive(Clone, Debug, PartialEq, Serialize)]
struct Message {
    author: String,
    text: String,
    /// `GetGameTimer` when it was sent, in milliseconds.
    time: i64,
}

thread_local! {
    static RECENT: RefCell<VecDeque<Message>> = const { RefCell::new(VecDeque::new()) };
    static SUBSCRIBERS: RefCell<Vec<FuncRef>> = const { RefCell::new(Vec::new()) };
}

fn banned_words() -> Vec<String> {
    let list = natives::get_convar(BANNED, DEFAULT_BANNED).unwrap_or_default();
    parse_banned(&list)
}

fn parse_banned(list: &str) -> Vec<String> {
    list.split(',')
        .map(|word| word.trim().to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

fn contains_banned(text: &str, banned: &[String]) -> Option<String> {
    let text = text.to_lowercase();
    banned
        .iter()
        .find(|word| text.contains(word.as_str()))
        .cloned()
}

/// Trims the text and limits its length; `None` if nothing is left.
fn clean(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.chars().take(MAX_TEXT).collect())
    }
}

fn remember(recent: &mut VecDeque<Message>, message: Message) {
    if recent.len() == HISTORY {
        recent.pop_front();
    }
    recent.push_back(message);
}

/// `post(author, text)`: sends a message to every player and subscriber.
/// Returns false if the text is empty or a handler of
/// `example-announcer:message` cancelled it.
#[fivers::export]
fn post(author: String, text: String) -> Result<bool> {
    let Some(text) = clean(&text) else {
        return Ok(false);
    };

    // Every resource gets a chance to veto it, as with any cancellable event.
    events::trigger_event(MESSAGE_EVENT, &(&author, &text))?;
    if events::was_event_canceled() {
        fivers::log::info!("message from {author} was vetoed");
        return Ok(false);
    }

    let message = Message {
        author,
        text,
        time: natives::get_game_timer(),
    };
    RECENT.with(|recent| remember(&mut recent.borrow_mut(), message.clone()));

    let chat = serde_json::json!({
        "color": [255, 200, 0],
        "args": [format!("[{}]", message.author), message.text],
    });
    events::trigger_client_event("chat:addMessage", -1, &chat)?;
    println!("[{}] {}", message.author, message.text);

    // A subscriber that fails, usually because its resource stopped, is
    // dropped. The list is taken out first, so a subscriber may subscribe
    // again or post from inside the call.
    let subscribers = SUBSCRIBERS.with(|list| std::mem::take(&mut *list.borrow_mut()));
    let alive: Vec<FuncRef> = subscribers
        .into_iter()
        .filter(|subscriber| subscriber.invoke(&(&message.author, &message.text)).is_ok())
        .collect();
    SUBSCRIBERS.with(|list| {
        let mut list = list.borrow_mut();
        let added = std::mem::replace(&mut *list, alive);
        list.extend(added);
    });
    Ok(true)
}

/// `subscribe(fn)`: calls `fn(author, text)` for every message sent from
/// now on.
#[fivers::export]
fn subscribe(subscriber: FuncRef) {
    SUBSCRIBERS.with(|list| list.borrow_mut().push(subscriber));
}

/// `subscribers()`: how many functions get the messages.
#[fivers::export]
fn subscribers() -> usize {
    SUBSCRIBERS.with(|list| list.borrow().len())
}

/// The banned words filter: one of the handlers that may veto a message.
#[fivers::event("example-announcer:message")]
fn filter(author: String, text: String) {
    if let Some(word) = contains_banned(&text, &banned_words()) {
        fivers::log::info!("{author} used the banned word {word:?}");
        events::cancel_event();
    }
}

/// `example-announcer:recent(count, reply)`: calls `reply(messages)` with the
/// last `count` messages, oldest first, each `{ author, text, time }`.
#[fivers::event("example-announcer:recent")]
fn recent(count: Option<usize>, reply: FuncRef) -> Result<()> {
    let count = count.unwrap_or(HISTORY);
    let messages: Vec<Message> = RECENT.with(|recent| {
        let recent = recent.borrow();
        recent
            .iter()
            .skip(recent.len().saturating_sub(count))
            .cloned()
            .collect()
    });
    reply.invoke(&(messages,))
}

/// `example-announcer:say(text)`, sent by a client: the author is the
/// player's name. Events from the server itself are ignored.
#[fivers::net_event("example-announcer:say")]
fn say(text: String) -> Result<()> {
    let Source::Player(id) = events::source() else {
        return Ok(());
    };
    let name = Player::new(id)
        .name()?
        .unwrap_or_else(|| format!("player {id}"));
    post(name, text).map(drop)
}

/// `/announce <text>`, restricted: needs the ace `command.announce`.
#[fivers::command("announce", restricted = true)]
fn announce(source: i32, _args: Vec<String>, raw: String) -> Result<()> {
    let text = raw
        .split_once(' ')
        .map(|(_, rest)| rest)
        .unwrap_or_default();
    let author = if source == 0 {
        "Server".to_owned()
    } else {
        Player::new(source)
            .name()?
            .unwrap_or_else(|| format!("player {source}"))
    };
    if !post(author, text.to_owned())? {
        println!("announce: the message was empty or vetoed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banned() {
        let words = parse_banned(" Spam, ,scam ");
        assert_eq!(words, ["spam", "scam"]);
        assert_eq!(contains_banned("no SPAM here", &words), Some("spam".into()));
        assert_eq!(contains_banned("hello", &words), None);
    }

    #[test]
    fn texts() {
        assert_eq!(clean("  hi  "), Some("hi".into()));
        assert_eq!(clean("   "), None);
        assert_eq!(clean(&"x".repeat(500)).unwrap().len(), MAX_TEXT);
    }

    #[test]
    fn history_is_bounded() {
        let mut recent = VecDeque::new();
        for time in 0..30 {
            let message = Message {
                author: "a".into(),
                text: "t".into(),
                time,
            };
            remember(&mut recent, message);
        }
        assert_eq!(recent.len(), HISTORY);
        assert_eq!(recent.front().unwrap().time, 10);
    }
}

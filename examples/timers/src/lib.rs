//! Time in a script: a loop that waits between beats, async exports that wait
//! for other resources, and reminders that can be cancelled before they fire.
//!
//! From Lua:
//!
//! ```lua
//! -- Waits up to 5 seconds for a resource to start; the caller gets the
//! -- result when the wait is over, without blocking the server.
//! local ok = exports['example-timers']:wait_for_resource('chat', 5000)
//! local all = exports['example-timers']:wait_for_resources({ 'chat', 'spawnmanager' }, 5000)
//!
//! -- Reminders, sent to a player's chat (or the console for 0) and as the
//! -- event example-timers:reminder.
//! local id = exports['example-timers']:remind(0, 60000, 'check the logs')
//! exports['example-timers']:cancel_reminder(id)
//! ```
//!
//! Players use `/remind 5m stretch your legs`, `/remind` to list and
//! `/remind_cancel <id>`. The beat interval is the convar
//! `timers_heartbeat_ms` and can change while the resource runs.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use fivers::executor;
use fivers::natives::server as natives;
use fivers::prelude::*;
use serde::Serialize;

const HEARTBEAT: &str = "timers_heartbeat_ms";
const DEFAULT_HEARTBEAT: i32 = 1000;
/// How often `wait_for_resource` looks at the resource state.
const POLL_MS: u32 = 100;

struct Reminder {
    target: i32,
    text: String,
    due: i64,
    task: JoinHandle<()>,
}

/// A pending reminder as the exports return it.
#[derive(Debug, Serialize)]
struct Pending {
    id: u32,
    target: i32,
    text: String,
    /// Milliseconds until it fires.
    due_in: i64,
}

thread_local! {
    static BEATS: Cell<u64> = const { Cell::new(0) };
    static NEXT_ID: Cell<u32> = const { Cell::new(0) };
    static REMINDERS: RefCell<BTreeMap<u32, Reminder>> = const { RefCell::new(BTreeMap::new()) };
}

/// The beat interval, read again before every beat. Values under 50 ms are
/// raised to 50, so a typo in the convar cannot flood the console.
fn heartbeat_ms() -> u32 {
    natives::get_convar_int(HEARTBEAT, DEFAULT_HEARTBEAT).max(50) as u32
}

/// `heartbeats()`: how many beats since the resource started.
#[fivers::export]
fn heartbeats() -> u64 {
    BEATS.with(Cell::get)
}

fn is_started(name: &str) -> bool {
    natives::get_resource_state(name).as_deref() == Some("started")
}

/// `wait_for_resource(name, timeout_ms)`: true once the resource is started,
/// false if it is not within the timeout.
#[fivers::export]
async fn wait_for_resource(name: String, timeout_ms: u32) -> bool {
    let deadline = executor::now() + i64::from(timeout_ms);
    loop {
        if is_started(&name) {
            return true;
        }
        if executor::now() >= deadline {
            return false;
        }
        wait(POLL_MS).await;
    }
}

/// `wait_for_resources(names, timeout_ms)`: waits for every resource at the
/// same time and returns one result per name, in order.
#[fivers::export]
async fn wait_for_resources(names: Vec<String>, timeout_ms: u32) -> Vec<bool> {
    let tasks: Vec<JoinHandle<bool>> = names
        .into_iter()
        .map(|name| spawn(wait_for_resource(name, timeout_ms)))
        .collect();
    let mut results = Vec::with_capacity(tasks.len());
    for task in tasks {
        results.push(task.await.unwrap_or(false));
    }
    results
}

fn deliver(id: u32, target: i32, text: &str) -> Result<()> {
    REMINDERS.with(|reminders| reminders.borrow_mut().remove(&id));
    events::trigger_event("example-timers:reminder", &(id, target, text))?;
    if target > 0 {
        let message = serde_json::json!({ "args": ["reminder", text] });
        events::trigger_client_event("chat:addMessage", target, &message)
    } else {
        println!("reminder #{id}: {text}");
        Ok(())
    }
}

/// `remind(target, ms, text)`: after `ms` milliseconds, sends `text` to the
/// player `target`, or prints it for 0. Returns the reminder's id.
#[fivers::export]
fn remind(target: i32, ms: u32, text: String) -> u32 {
    let id = NEXT_ID.with(|next| {
        next.set(next.get() + 1);
        next.get()
    });
    let due = executor::now() + i64::from(ms);
    let message = text.clone();
    let task = set_timeout(ms, move || {
        if let Err(error) = deliver(id, target, &message) {
            fivers::log::error!("reminder #{id}: {error}");
        }
    });
    let reminder = Reminder {
        target,
        text,
        due,
        task,
    };
    REMINDERS.with(|reminders| reminders.borrow_mut().insert(id, reminder));
    id
}

/// `cancel_reminder(id)`: false if there is no such pending reminder.
#[fivers::export]
fn cancel_reminder(id: u32) -> bool {
    match REMINDERS.with(|reminders| reminders.borrow_mut().remove(&id)) {
        Some(reminder) => {
            reminder.task.abort();
            true
        }
        None => false,
    }
}

/// `pending_reminders()`: the reminders that have not fired, by id, each
/// `{ id, target, text, due_in }`.
#[fivers::export]
fn pending_reminders() -> Vec<Pending> {
    let now = executor::now();
    REMINDERS.with(|reminders| {
        reminders
            .borrow()
            .iter()
            .map(|(&id, reminder)| Pending {
                id,
                target: reminder.target,
                text: reminder.text.clone(),
                due_in: (reminder.due - now).max(0),
            })
            .collect()
    })
}

/// "90" and "90s" are seconds, "5m" minutes, "2h" hours.
fn parse_duration(text: &str) -> Option<u32> {
    let (number, unit) = match text.char_indices().last()? {
        (at, 's' | 'm' | 'h') => text.split_at(at),
        _ => (text, "s"),
    };
    let number: u32 = number.parse().ok()?;
    let seconds = match unit {
        "s" => number,
        "m" => number.checked_mul(60)?,
        _ => number.checked_mul(3600)?,
    };
    seconds.checked_mul(1000)
}

fn reply(source: i32, line: &str) -> Result<()> {
    if source == 0 {
        println!("{line}");
        Ok(())
    } else {
        let message = serde_json::json!({ "args": ["timers", line] });
        events::trigger_client_event("chat:addMessage", source, &message)
    }
}

/// `/remind` lists your reminders, `/remind <time> <text>` adds one.
#[fivers::command("remind")]
fn remind_command(source: i32, args: Vec<String>) -> Result<()> {
    let Some((time, words)) = args.split_first() else {
        let mine: Vec<String> = pending_reminders()
            .into_iter()
            .filter(|reminder| reminder.target == source)
            .map(|reminder| {
                let seconds = reminder.due_in / 1000;
                format!("#{} in {seconds}s: {}", reminder.id, reminder.text)
            })
            .collect();
        let line = if mine.is_empty() {
            "no reminders".to_owned()
        } else {
            mine.join(" | ")
        };
        return reply(source, &line);
    };
    let (Some(ms), false) = (parse_duration(time), words.is_empty()) else {
        return reply(source, "usage: remind <90s|5m|2h> <text>");
    };
    let id = remind(source, ms, words.join(" "));
    reply(source, &format!("reminder #{id} set"))
}

/// `/remind_cancel <id>`: only your own reminders.
#[fivers::command("remind_cancel")]
fn remind_cancel_command(source: i32, args: Vec<String>) -> Result<()> {
    let Some(id) = args.first().and_then(|id| id.parse::<u32>().ok()) else {
        return reply(source, "usage: remind_cancel <id>");
    };
    let mine = REMINDERS.with(|reminders| {
        reminders
            .borrow()
            .get(&id)
            .is_some_and(|reminder| reminder.target == source)
    });
    let line = if mine && cancel_reminder(id) {
        format!("reminder #{id} cancelled")
    } else {
        format!("you have no reminder #{id}")
    };
    reply(source, &line)
}

#[fivers::main]
fn main() {
    // The heartbeat runs as long as the resource does: when it stops, the
    // task stops with it.
    spawn(async {
        loop {
            wait(heartbeat_ms()).await;
            let beats = BEATS.with(|beats| {
                beats.set(beats.get() + 1);
                beats.get()
            });
            if let Err(error) = events::trigger_event("example-timers:heartbeat", &beats) {
                fivers::log::error!("heartbeat: {error}");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::parse_duration;

    #[test]
    fn durations() {
        assert_eq!(parse_duration("90"), Some(90_000));
        assert_eq!(parse_duration("90s"), Some(90_000));
        assert_eq!(parse_duration("5m"), Some(300_000));
        assert_eq!(parse_duration("2h"), Some(7_200_000));
        for bad in ["", "m", "-5", "5x", "1.5m", "9999999h"] {
            assert_eq!(parse_duration(bad), None, "{bad:?}");
        }
    }
}

//! Notes kept per owner in the resource KVP, so they survive restarts, with a
//! JSON backup in the resource folder. The exports return errors that Lua
//! and JS callers receive as script errors.
//!
//! From Lua:
//!
//! ```lua
//! local id = exports['example-notes']:add_note('alice', 'buy milk')
//! local list = exports['example-notes']:notes('alice') -- { { id = 1, text = 'buy milk' } }
//! exports['example-notes']:delete_note('alice', id)
//! local ok, err = pcall(function()
//!     return exports['example-notes']:add_note('alice', '')
//! end) -- false, "... a note needs some text"
//! ```
//!
//! Players use `/note <text>`, `/note` to list theirs and `/note_del <id>`.

use std::fmt;

use fivers::natives::server as natives;
use fivers::prelude::*;
use serde::{Deserialize, Serialize};

const MAX_TEXT: usize = 200;
const MAX_OWNER: usize = 64;
/// The last id given to a note, shared by every owner.
const LAST_ID: &str = "notes:last_id";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Note {
    id: u32,
    text: String,
}

/// What can go wrong. A handler that returns `Result<T, NoteError>` fails
/// with the `Display` text of the error.
#[derive(Debug)]
enum NoteError {
    BadOwner,
    EmptyText,
    TooLong,
    NotFound(u32),
    NoBackup(String),
    BadBackup(String),
    Host(fivers::Error),
}

impl fmt::Display for NoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadOwner => write!(
                f,
                "an owner is 1 to {MAX_OWNER} letters, digits, '_' or '-'"
            ),
            Self::EmptyText => write!(f, "a note needs some text"),
            Self::TooLong => write!(f, "a note is at most {MAX_TEXT} characters"),
            Self::NotFound(id) => write!(f, "there is no note {id}"),
            Self::NoBackup(owner) => write!(f, "there is no backup for {owner}"),
            Self::BadBackup(why) => write!(f, "the backup cannot be read: {why}"),
            Self::Host(error) => write!(f, "{error}"),
        }
    }
}

impl From<fivers::Error> for NoteError {
    fn from(error: fivers::Error) -> Self {
        Self::Host(error)
    }
}

type NoteResult<T> = std::result::Result<T, NoteError>;

/// The owner is part of KVP keys and of a file name, so only safe characters
/// are allowed: no ':' (the key separator), no '/' or '.'.
fn check_owner(owner: &str) -> NoteResult<()> {
    let valid = !owner.is_empty()
        && owner.len() <= MAX_OWNER
        && owner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if valid {
        Ok(())
    } else {
        Err(NoteError::BadOwner)
    }
}

fn check_text(text: &str) -> NoteResult<&str> {
    let text = text.trim();
    if text.is_empty() {
        Err(NoteError::EmptyText)
    } else if text.chars().count() > MAX_TEXT {
        Err(NoteError::TooLong)
    } else {
        Ok(text)
    }
}

fn prefix(owner: &str) -> String {
    format!("note:{owner}:")
}

fn key(owner: &str, id: u32) -> String {
    format!("note:{owner}:{id}")
}

fn backup_file(owner: &str) -> String {
    format!("backup-{owner}.json")
}

fn this_resource() -> String {
    natives::get_current_resource_name().unwrap_or_default()
}

fn read_notes(owner: &str) -> NoteResult<Vec<Note>> {
    check_owner(owner)?;
    let prefix = prefix(owner);
    let mut notes: Vec<Note> = fivers::kvp::keys(&prefix)?
        .into_iter()
        .filter_map(|key| {
            let id = key.strip_prefix(&prefix)?.parse().ok()?;
            let text = natives::get_resource_kvp_string(key.as_str())?;
            Some(Note { id, text })
        })
        .collect();
    notes.sort_by_key(|note| note.id);
    Ok(notes)
}

/// `add_note(owner, text)`: stores a note and returns its id.
#[fivers::export]
fn add_note(owner: String, text: String) -> NoteResult<u32> {
    check_owner(&owner)?;
    let text = check_text(&text)?;
    let id = natives::get_resource_kvp_int(LAST_ID) as u32 + 1;
    natives::set_resource_kvp_int(LAST_ID, id as i32);
    natives::set_resource_kvp(key(&owner, id).as_str(), text);
    natives::flush_resource_kvp();
    Ok(id)
}

/// `notes(owner)`: the notes of an owner, oldest first.
#[fivers::export]
fn notes(owner: String) -> NoteResult<Vec<Note>> {
    read_notes(&owner)
}

/// `delete_note(owner, id)`: fails if the owner has no such note.
#[fivers::export]
fn delete_note(owner: String, id: u32) -> NoteResult<()> {
    check_owner(&owner)?;
    let key = key(&owner, id);
    if natives::get_resource_kvp_string(key.as_str()).is_none() {
        return Err(NoteError::NotFound(id));
    }
    natives::delete_resource_kvp(key.as_str());
    natives::flush_resource_kvp();
    Ok(())
}

/// `clear_notes(owner)`: deletes every note of an owner and returns how many
/// there were.
#[fivers::export]
fn clear_notes(owner: String) -> NoteResult<usize> {
    let notes = read_notes(&owner)?;
    for note in &notes {
        natives::delete_resource_kvp(key(&owner, note.id).as_str());
    }
    natives::flush_resource_kvp();
    Ok(notes.len())
}

/// `backup_notes(owner)`: writes the notes of an owner to
/// `backup-<owner>.json` in the resource folder and returns how many.
#[fivers::export]
fn backup_notes(owner: String) -> NoteResult<usize> {
    let notes = read_notes(&owner)?;
    let json = serde_json::to_string_pretty(&notes)
        .map_err(|error| NoteError::BadBackup(error.to_string()))?;
    let file = backup_file(&owner);
    if !natives::save_resource_file(this_resource().as_str(), file.as_str(), json) {
        return Err(NoteError::Host(fivers::Error::Native(format!(
            "cannot write {file}"
        ))));
    }
    Ok(notes.len())
}

/// `restore_notes(owner)`: replaces the notes of an owner with the backup,
/// keeping their ids, and returns how many.
#[fivers::export]
fn restore_notes(owner: String) -> NoteResult<usize> {
    check_owner(&owner)?;
    let json = natives::load_resource_file(this_resource().as_str(), backup_file(&owner).as_str())
        .ok_or_else(|| NoteError::NoBackup(owner.clone()))?;
    let notes: Vec<Note> =
        serde_json::from_str(&json).map_err(|error| NoteError::BadBackup(error.to_string()))?;
    clear_notes(owner.clone())?;
    let mut last = natives::get_resource_kvp_int(LAST_ID) as u32;
    for note in &notes {
        natives::set_resource_kvp(key(&owner, note.id).as_str(), note.text.as_str());
        last = last.max(note.id);
    }
    natives::set_resource_kvp_int(LAST_ID, last as i32);
    natives::flush_resource_kvp();
    Ok(notes.len())
}

/// The owner of the notes of whoever runs a command: `console` for the
/// server console, the license of a player.
fn command_owner(source: i32) -> NoteResult<String> {
    if source == 0 {
        return Ok("console".to_owned());
    }
    let license = Player::new(source)
        .identifier("license")?
        .ok_or(NoteError::BadOwner)?;
    Ok(license.trim_start_matches("license:").to_owned())
}

fn reply(source: i32, line: &str) -> Result<()> {
    if source == 0 {
        println!("{line}");
        Ok(())
    } else {
        let message = serde_json::json!({ "args": ["notes", line] });
        events::trigger_client_event("chat:addMessage", source, &message)
    }
}

/// `/note` lists your notes, `/note <text>` adds one.
#[fivers::command("note")]
fn note_command(source: i32, args: Vec<String>) -> Result<()> {
    let outcome = command_owner(source).and_then(|owner| {
        if args.is_empty() {
            let lines: Vec<String> = read_notes(&owner)?
                .iter()
                .map(|note| format!("#{} {}", note.id, note.text))
                .collect();
            Ok(if lines.is_empty() {
                "no notes".to_owned()
            } else {
                lines.join(" | ")
            })
        } else {
            add_note(owner, args.join(" ")).map(|id| format!("note #{id} saved"))
        }
    });
    reply(source, &outcome.unwrap_or_else(|error| error.to_string()))
}

/// `/note_del <id>`.
#[fivers::command("note_del")]
fn note_del_command(source: i32, args: Vec<String>) -> Result<()> {
    let Some(id) = args.first().and_then(|id| id.parse().ok()) else {
        return reply(source, "usage: note_del <id>");
    };
    let outcome = command_owner(source)
        .and_then(|owner| delete_note(owner, id))
        .map(|()| format!("note #{id} deleted"));
    reply(source, &outcome.unwrap_or_else(|error| error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owners() {
        assert!(check_owner("alice").is_ok());
        assert!(check_owner("a_b-9").is_ok());
        for bad in ["", "a:b", "../x", "a b", &"x".repeat(MAX_OWNER + 1)] {
            assert!(check_owner(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn texts() {
        assert_eq!(check_text("  hi ").unwrap(), "hi");
        assert!(matches!(check_text("   "), Err(NoteError::EmptyText)));
        let long = "é".repeat(MAX_TEXT + 1);
        assert!(matches!(check_text(&long), Err(NoteError::TooLong)));
        assert!(check_text(&long[2..]).is_ok());
    }
}

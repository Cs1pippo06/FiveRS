// SPDX-License-Identifier: GPL-3.0-only
//! Logs to Discord webhooks (server/modules/logging/discord.lua):
//! `ESX.DiscordLog` and `ESX.DiscordLogFields`.

use fivers::natives::server as natives;
use fivers::Value;

use crate::bridge::config_get;
use crate::lua::{self, get, obj, s, tostring};

const FOOTER_ICON: &str =
    "https://cdn.discordapp.com/attachments/944789399852417096/1020099828266586193/blanc-800x800.png";
const AUTHOR_ICON: &str =
    "https://cdn.discordapp.com/emojis/939245183621558362.webp?size=128&quality=lossless";

/// `os.date()`: the local date and time, as the C library writes `%c`.
fn os_date() -> String {
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let utc = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let local = utc + fivers::time::local_offset(utc) as i64;
    let days = local.div_euclid(86_400);
    let secs = local.rem_euclid(86_400);
    // Civil date from the day number (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{} {} {:>2} {:02}:{:02}:{:02} {}",
        DAYS[days.rem_euclid(7) as usize],
        MONTHS[(month - 1) as usize],
        day,
        secs / 3600,
        secs % 3600 / 60,
        secs % 60,
        year
    )
}

fn webhook(name: &Value) -> Value {
    let logs = config_get("DiscordLogs");
    let hooks = get(&logs, "Webhooks").cloned().unwrap_or(Value::Nil);
    lua::get_key(&hooks, name)
        .or_else(|| get(&hooks, "default"))
        .cloned()
        .unwrap_or(Value::Nil)
}

fn color(name: &Value) -> Value {
    let logs = config_get("DiscordLogs");
    let colors = get(&logs, "Colors").cloned().unwrap_or(Value::Nil);
    lua::get_key(&colors, name)
        .or_else(|| get(&colors, "default"))
        .cloned()
        .unwrap_or(Value::Nil)
}

fn send(hook: Value, embed: Value) {
    let Some(url) = lua::str_of(&hook).map(str::to_string) else {
        crate::util::script_error("bad argument #1 to 'PerformHttpRequest' (string expected)");
        return;
    };
    let body = crate::json::encode(&obj(vec![
        ("username", s("Logs")),
        ("embeds", Value::Array(vec![embed])),
    ]));
    let request = obj(vec![
        ("url", s(url)),
        ("method", s("POST")),
        ("data", s(body)),
        (
            "headers",
            obj(vec![("Content-Type", s("application/json"))]),
        ),
        ("followLocation", Value::Boolean(true)),
    ]);
    natives::perform_http_request_internal_ex(&request);
}

fn embed(title: &Value, color_name: &Value, extra: Vec<(&str, Value)>) -> Value {
    let mut pairs = vec![
        ("title", title.clone()),
        ("color", color(color_name)),
        (
            "footer",
            obj(vec![
                ("text", s(format!("| ESX Logs | {}", os_date()))),
                ("icon_url", s(FOOTER_ICON)),
            ]),
        ),
    ];
    pairs.extend(extra);
    pairs.push((
        "author",
        obj(vec![
            ("name", s("ESX Framework")),
            ("icon_url", s(AUTHOR_ICON)),
        ]),
    ));
    obj(pairs)
}

/// `ESX.DiscordLog(name, title, color, message)`.
pub fn discord_log(name: &Value, title: &Value, color: &Value, message: &Value) {
    send(
        webhook(name),
        embed(title, color, vec![("description", message.clone())]),
    );
}

/// `ESX.DiscordLogFields(name, title, color, fields)`.
pub fn discord_log_fields(name: &Value, title: &Value, color: &Value, fields: &Value) {
    let fields: Vec<Value> = lua::ipairs(fields)
        .into_iter()
        .map(|field| {
            let mut field = field.clone();
            let value = get(&field, "value")
                .map(tostring)
                .unwrap_or_else(|| "nil".into());
            lua::set(&mut field, "value", s(value));
            field
        })
        .collect();
    send(
        webhook(name),
        embed(
            title,
            color,
            vec![("fields", Value::Array(fields)), ("description", s(""))],
        ),
    );
}

/// A field of the admin logs: name, value, inline.
pub fn field(name: &str, value: Value) -> Value {
    obj(vec![
        ("name", s(name)),
        ("value", value),
        ("inline", Value::Boolean(true)),
    ])
}

/// The log of an admin command, when `Config.AdminLogging` is on: the
/// player who ran it and the fields after.
pub fn admin_log(title: &str, player: Option<&crate::player::P>, fields: Vec<Value>) {
    if !crate::bridge::config_bool("AdminLogging") {
        return;
    }
    let (name, id) = match player {
        Some(p) => {
            let p = p.borrow();
            (p.name.clone(), Value::from(p.source))
        }
        None => (s("Server Console"), s("Unknown ID")),
    };
    let mut all = vec![field("Player", name), field("ID", id)];
    all.extend(fields);
    discord_log_fields(&s("UserActions"), &s(title), &s("pink"), &Value::Array(all));
}

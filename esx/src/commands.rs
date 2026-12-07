// SPDX-License-Identifier: GPL-3.0-only
//! Commands (server/modules/commands/*.lua): `ESX.RegisterCommand`, the
//! checks of the arguments, and the commands of es_extended.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::{Callback, FuncRef, Value};

use crate::bridge::{config_bool, config_get};
use crate::logging::{admin_log, field};
use crate::lua::{self, get, obj, s, str_of, tostring, truthy, Num};
use crate::player::{self, P};
use crate::util::{method, method1, notify, script_error, tr};
use crate::{onesync, registry, session, weapons};

/// What a command was given, after the checks of its suggestion.
#[derive(Clone)]
enum Arg {
    Value(Value),
    Player(P),
}

/// The arguments of a command: by name after the checks, or the words.
#[derive(Clone, Default)]
pub struct Args {
    named: Vec<(Value, Arg)>,
    words: Vec<String>,
    parsed: bool,
}

impl Args {
    fn find(&self, name: &str) -> Option<&Arg> {
        self.named
            .iter()
            .find(|(k, _)| str_of(k) == Some(name))
            .map(|(_, v)| v)
    }

    /// `args[name]`, a player as its id.
    pub fn value(&self, name: &str) -> Value {
        match self.find(name) {
            Some(Arg::Value(v)) => v.clone(),
            Some(Arg::Player(p)) => Value::from(p.borrow().source),
            None => Value::Nil,
        }
    }

    /// `args[name]` of type `player`.
    pub fn player(&self, name: &str) -> Option<P> {
        match self.find(name) {
            Some(Arg::Player(p)) => Some(p.clone()),
            _ => None,
        }
    }

    fn set(&mut self, name: &Value, arg: Arg) {
        self.named.retain(|(k, _)| !lua::same_key(k, name));
        self.named.push((name.clone(), arg));
    }

    /// The table that a Lua callback receives.
    fn to_lua(&self) -> Value {
        if !self.parsed {
            return Value::Array(self.words.iter().map(|w| s(w.as_str())).collect());
        }
        if self.named.is_empty() {
            return lua::empty();
        }
        Value::Map(
            self.named
                .iter()
                .map(|(k, v)| {
                    let v = match v {
                        Arg::Value(v) => v.clone(),
                        Arg::Player(p) => player::to_value(p),
                    };
                    (k.clone(), v)
                })
                .collect(),
        )
    }
}

type ShowError = Rc<dyn Fn(String)>;
type RustHandler = Rc<dyn Fn(Option<P>, Args, ShowError)>;

#[derive(Clone)]
enum Handler {
    Lua(FuncRef),
    Rust(RustHandler),
}

/// A check of a built-in command: `Validator = { validate, err }`.
#[derive(Clone)]
struct Validator {
    arg: &'static str,
    check: fn(&Value) -> bool,
    err: String,
}

#[derive(Clone)]
struct Command {
    group: Value,
    handler: Handler,
    allow_console: bool,
    suggestion: Value,
    validators: Vec<Validator>,
}

thread_local! {
    static COMMANDS: RefCell<HashMap<String, Command>> = RefCell::new(HashMap::new());
    static ORDER: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn command(name: &str) -> Option<Command> {
    COMMANDS.with(|c| c.borrow().get(name).cloned())
}

/// `Core.RegisteredCommands`, as clients receive it for the suggestions.
pub fn registered() -> Value {
    let pairs: Vec<(Value, Value)> = ORDER.with(|o| {
        o.borrow()
            .iter()
            .filter_map(|name| {
                let c = command(name)?;
                let mut entry = vec![("group", c.group.clone())];
                if c.allow_console {
                    entry.push(("allowConsole", Value::Boolean(true)));
                }
                if !c.suggestion.is_nil() {
                    entry.push(("suggestion", c.suggestion.clone()));
                }
                Some((s(name.as_str()), obj(entry)))
            })
            .collect()
    });
    if pairs.is_empty() {
        lua::empty()
    } else {
        Value::Map(pairs)
    }
}

fn for_each_group(group: &Value, mut f: impl FnMut(&Value)) {
    match group {
        Value::Array(_) | Value::Map(_) => {
            for g in lua::ipairs(group) {
                f(g);
            }
        }
        other => f(other),
    }
}

/// `ESX.RegisterCommand(name, group, cb, allowConsole, suggestion)`.
fn register(
    name: &Value,
    group: Value,
    handler: Handler,
    allow_console: bool,
    suggestion: Value,
    validators: Vec<Validator>,
) {
    if matches!(name, Value::Array(_) | Value::Map(_)) {
        for n in lua::ipairs(name) {
            register(
                n,
                group.clone(),
                handler.clone(),
                allow_console,
                suggestion.clone(),
                validators.clone(),
            );
        }
        return;
    }
    let name = tostring(name);
    let previous = command(&name);
    if let Some(previous) = &previous {
        println!("[^3WARNING^7] Command ^5\"{name}\" ^7already registered, overriding command");
        if !previous.suggestion.is_nil() {
            let _ =
                events::trigger_client_event("chat:removeSuggestion", -1, &(format!("/{name}"),));
        }
        for_each_group(&previous.group, |g| {
            let _ = commands::execute_command(&format!(
                "remove_ace group.{} command.{name} allow",
                tostring(g)
            ));
        });
    }

    let mut suggestion = suggestion;
    if truthy(&suggestion) {
        if get(&suggestion, "arguments").is_none() {
            lua::set(&mut suggestion, "arguments", lua::empty());
        }
        if get(&suggestion, "help").is_none() {
            lua::set(&mut suggestion, "help", s(""));
        }
        let _ = events::trigger_client_event(
            "chat:addSuggestion",
            -1,
            &(
                format!("/{name}"),
                get(&suggestion, "help").cloned().unwrap_or(Value::Nil),
                get(&suggestion, "arguments").cloned().unwrap_or(Value::Nil),
            ),
        );
    } else {
        suggestion = Value::Nil;
    }

    for_each_group(&group, |g| {
        let _ = commands::execute_command(&format!(
            "add_ace group.{} command.{name} allow",
            tostring(g)
        ));
    });
    COMMANDS.with(|c| {
        c.borrow_mut().insert(
            name.clone(),
            Command {
                group,
                handler,
                allow_console,
                suggestion,
                validators,
            },
        )
    });
    if previous.is_some() {
        return;
    }
    ORDER.with(|o| o.borrow_mut().push(name.clone()));
    let command_name = name.clone();
    let _ = commands::register_command(&name, true, move |source: i32, args: Vec<String>| {
        run(&command_name, source as i64, args);
    });
}

/// The first number in the text, as `text:match("(-?%d+%.?%d*)")`.
fn coordinate(text: &str) -> Option<Num> {
    let bytes = text.as_bytes();
    for start in 0..bytes.len() {
        let digits_from =
            if bytes[start] == b'-' && bytes.get(start + 1).is_some_and(u8::is_ascii_digit) {
                start + 1
            } else if bytes[start].is_ascii_digit() {
                start
            } else {
                continue;
            };
        let mut end = digits_from;
        while bytes.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
        if bytes.get(end) == Some(&b'.') {
            end += 1;
            while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                end += 1;
            }
        }
        return lua::parse_number(&text[start..end]);
    }
    None
}

/// The handler of a command: the checks of its suggestion, then its callback.
fn run(name: &str, source: i64, words: Vec<String>) {
    let Some(command) = command(name) else {
        return;
    };
    if !command.allow_console && source == 0 {
        println!("[^3WARNING^7] ^5{}^0", tr("commanderror_console", &[]));
        return;
    }
    let xplayer = if source == 0 {
        None
    } else {
        player::get_player(source)
    };
    let mut err: Option<String> = None;
    let mut args = Args {
        words: words.clone(),
        ..Args::default()
    };

    if !command.suggestion.is_nil() {
        let arguments = get(&command.suggestion, "arguments").cloned();
        let count = arguments.as_ref().map(lua::len).unwrap_or(0);
        if get(&command.suggestion, "validate").is_some_and(truthy) && words.len() != count {
            err = Some(tr(
                "commanderror_argumentmismatch",
                &[Value::from(words.len() as i64), Value::from(count as i64)],
            ));
        }
        if let (None, Some(arguments)) = (&err, &arguments) {
            args.parsed = true;
            for (index, v) in lua::ipairs(arguments).into_iter().enumerate() {
                let k = index + 1;
                let word = words.get(index).map(String::as_str);
                let vname = get(v, "name").cloned().unwrap_or(Value::Nil);
                match get(v, "type").and_then(str_of) {
                    Some("number") => match word.and_then(lua::parse_number) {
                        Some(n) => args.set(&vname, Arg::Value(n.value())),
                        None => {
                            err = Some(tr(
                                "commanderror_argumentmismatch_number",
                                &[Value::from(k as i64)],
                            ))
                        }
                    },
                    Some(kind @ ("player" | "playerId")) => {
                        let target = if word == Some("me") {
                            Some(Num::Int(source))
                        } else {
                            word.and_then(lua::parse_number)
                        };
                        match target {
                            Some(target) => {
                                let id = (target.f().fract() == 0.0).then(|| target.f() as i64);
                                match id.and_then(player::get_player) {
                                    Some(p) if kind == "player" => args.set(&vname, Arg::Player(p)),
                                    Some(_) => args.set(&vname, Arg::Value(target.value())),
                                    None => err = Some(tr("commanderror_invalidplayerid", &[])),
                                }
                            }
                            None => {
                                err = Some(tr(
                                    "commanderror_argumentmismatch_number",
                                    &[Value::from(k as i64)],
                                ))
                            }
                        }
                    }
                    Some("string") => {
                        if word.and_then(lua::parse_number).is_none() {
                            args.set(&vname, Arg::Value(word.map(s).unwrap_or(Value::Nil)));
                        } else {
                            err = Some(tr(
                                "commanderror_argumentmismatch_string",
                                &[Value::from(k as i64)],
                            ));
                        }
                    }
                    Some("item") => match word {
                        Some(w) if registry::item_exists(w) => args.set(&vname, Arg::Value(s(w))),
                        _ => err = Some(tr("commanderror_invaliditem", &[])),
                    },
                    Some("weapon") => {
                        let value = word.map(s).unwrap_or(Value::Nil);
                        match weapons::weapon(&value) {
                            Ok(_) => {
                                args.set(&vname, Arg::Value(s(word.unwrap_or("").to_uppercase())))
                            }
                            Err(e) => {
                                script_error(&format!(
                                    "@es_extended/server/modules/commands/register.lua: {e}"
                                ));
                                return;
                            }
                        }
                    }
                    Some("any") => args.set(&vname, Arg::Value(word.map(s).unwrap_or(Value::Nil))),
                    Some("merge") => {
                        let length: usize = words.iter().take(k - 1).map(|w| w.len() + 1).sum();
                        let merge = words.join(" ");
                        let rest = merge.get(length..).unwrap_or("").to_string();
                        args.set(&vname, Arg::Value(s(rest)));
                    }
                    Some("coordinate") => match word {
                        Some(w) => match coordinate(w) {
                            Some(n) => args.set(&vname, Arg::Value(n.value())),
                            None => {
                                err = Some(tr(
                                    "commanderror_argumentmismatch_number",
                                    &[Value::from(k as i64)],
                                ))
                            }
                        },
                        None => {
                            script_error("@es_extended/server/modules/commands/register.lua: attempt to index a nil value");
                            return;
                        }
                    },
                    _ => {}
                }

                if err.is_none() {
                    let lua_validator = get(v, "Validator")
                        .and_then(|x| get(x, "validate"))
                        .and_then(lua::func);
                    let candidate = args.value(&tostring(&vname));
                    if let Some(validate) = lua_validator {
                        let candidate = match args.find(&tostring(&vname)) {
                            Some(Arg::Player(p)) => player::to_value(p),
                            _ => candidate,
                        };
                        let ok = validate
                            .call::<_, Value>(&(candidate,))
                            .is_ok_and(|r| r == Value::Boolean(true));
                        if !ok {
                            err = Some(
                                get(v, "Validator")
                                    .and_then(|x| get(x, "err"))
                                    .map(tostring)
                                    .unwrap_or_else(|| tr("commanderror_argumentmismatch", &[])),
                            );
                        }
                    } else if let Some(check) = command
                        .validators
                        .iter()
                        .find(|c| str_of(&vname) == Some(c.arg))
                    {
                        if !(check.check)(&candidate) {
                            err = Some(check.err.clone());
                        }
                    }
                }

                // Backwards compatibility: `validate = false` on an argument.
                if get(v, "validate") == Some(&Value::Boolean(false)) {
                    err = None;
                }
                if err.is_some() {
                    break;
                }
            }
        }
    }

    let show: ShowError = {
        let xplayer = xplayer.clone();
        Rc::new(move |message: String| {
            if source == 0 {
                println!("[^3WARNING^7] {message}^7");
            } else if let Some(p) = &xplayer {
                notify(p, message);
            } else {
                script_error("attempt to index a nil value (local 'xPlayer')");
            }
        })
    };

    if let Some(err) = err {
        show(err);
        return;
    }

    match &command.handler {
        Handler::Rust(f) => f(xplayer, args, show),
        Handler::Lua(f) => {
            let first = xplayer
                .as_ref()
                .map(player::to_value)
                .unwrap_or(Value::Boolean(false));
            let show_error = Callback::new(move |message: Value| show(tostring(&message)));
            if let Err(e) = f.call::<_, Value>(&(first, args.to_lua(), &show_error)) {
                script_error(&e.to_string());
            }
        }
    }
}

/// `ESX.RegisterCommand` as other resources call it.
pub fn register_lua(args: &[Value]) {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let Some(cb) = lua::func(&arg(2)) else {
        script_error("ESX.RegisterCommand: the callback is not a function");
        return;
    };
    register(
        &arg(0),
        arg(1),
        Handler::Lua(cb),
        truthy(&arg(3)),
        arg(4),
        Vec::new(),
    );
}

// --- the commands of es_extended -------------------------------------------------------

/// `Core.FilterCommandGroups(Config.CommandPermissions[name], name)`.
fn groups(name: &str) -> Value {
    let permissions = config_get("CommandPermissions");
    match get(&permissions, name) {
        Some(g @ (Value::Array(_) | Value::Map(_))) if lua::len(g) > 0 => g.clone(),
        _ => {
            println!("[^3WARNING^7] Command ^5{name}^7 has no entry in ^5Config.CommandPermissions^7, restricting it to ^5admin^7");
            Value::Array(vec![s("admin")])
        }
    }
}

fn names(list: &[&str]) -> Value {
    if list.len() == 1 {
        s(list[0])
    } else {
        Value::Array(list.iter().map(|n| s(*n)).collect())
    }
}

fn argument(name: &str, help: &str, kind: &str) -> Value {
    obj(vec![
        ("name", s(name)),
        ("help", s(tr(help, &[]))),
        ("type", s(kind)),
    ])
}

fn player_argument() -> Value {
    argument("playerId", "commandgeneric_playerid", "player")
}

fn suggestion(help: &str, validate: bool, arguments: Vec<Value>) -> Value {
    obj(vec![
        ("help", s(tr(help, &[]))),
        ("validate", Value::Boolean(validate)),
        ("arguments", Value::Array(arguments)),
    ])
}

fn help_only(help: &str) -> Value {
    obj(vec![("help", s(tr(help, &[])))])
}

struct Def {
    names: &'static [&'static str],
    permission: &'static str,
    console: bool,
    suggestion: Value,
    validators: Vec<Validator>,
    handler: RustHandler,
}

fn def(
    names: &'static [&'static str],
    permission: &'static str,
    console: bool,
    suggestion: Value,
    handler: impl Fn(Option<P>, Args, ShowError) + 'static,
) -> Def {
    Def {
        names,
        permission,
        console,
        suggestion,
        validators: Vec::new(),
        handler: Rc::new(handler),
    }
}

fn add(d: Def) {
    register(
        &names(d.names),
        groups(d.permission),
        Handler::Rust(d.handler),
        d.console,
        d.suggestion,
        d.validators,
    );
}

/// The player in the handler of a command that the console cannot run:
/// Lua indexes `xPlayer`, which is `false` from the console.
fn need(player: Option<P>) -> Option<P> {
    if player.is_none() {
        script_error("attempt to index a boolean value (local 'xPlayer')");
    }
    player
}

fn target_name(p: &P) -> Value {
    p.borrow().name.clone()
}

fn positive(v: &Value) -> bool {
    Num::of(v).is_some_and(|n| n.f() > 0.0)
}

fn print_vectors(ped: i32) {
    let c = natives::get_entity_coords(ped);
    let h = natives::get_entity_heading(ped);
    let f = |x: f32| lua::format_float(x as f64);
    println!(
        "Coords - Vector3: ^5vector3({}, {}, {})^0",
        f(c.x),
        f(c.y),
        f(c.z)
    );
    println!(
        "Coords - Vector4: ^5vector4({}, {}, {}, {})^0",
        f(c.x),
        f(c.y),
        f(c.z),
        f(h)
    );
}

fn system_commands() {
    add(def(
        &["clear", "cls"],
        "clear",
        false,
        help_only("command_clear"),
        |p, _, _| {
            if let Some(p) = need(p) {
                method(&p, "triggerEvent", &[s("chat:clear")]);
            }
        },
    ));
    add(def(
        &["clearall", "clsall"],
        "clearall",
        true,
        help_only("command_clearall"),
        |p, _, _| {
            let _ = events::trigger_client_event("chat:clear", -1, &());
            admin_log("Clear Chat /clearall Triggered!", p.as_ref(), vec![]);
        },
    ));
    add(def(
        &["refreshjobs"],
        "refreshjobs",
        true,
        help_only("command_clearall"),
        |_, _, _| {
            spawn_now(async {
                if let Err(e) = registry::refresh_jobs().await {
                    script_error(&e);
                }
            });
        },
    ));
    add(def(
        &["save"],
        "save",
        true,
        suggestion("command_save", true, vec![player_argument()]),
        |_, args, _| {
            if let Some(target) = args.player("playerId") {
                let source = target.borrow().source;
                session::save_player(Some(target), None, false);
                println!("[^2Info^0] Saved Player - ^5{source}^0");
            }
        },
    ));
    add(def(
        &["saveall"],
        "saveall",
        true,
        help_only("command_saveall"),
        |_, _, _| {
            session::save_players(None);
        },
    ));
    add(def(&["group"], "group", false, Value::Nil, |p, _, _| {
        if let Some(p) = need(p) {
            println!(
                "{}, you are currently: ^5{}^0",
                tostring(&method1(&p, "getName", &[])),
                tostring(&method1(&p, "getGroup", &[]))
            );
        }
    }));
    add(def(&["job"], "job", false, Value::Nil, |p, _, _| {
        if let Some(p) = need(p) {
            let job = method1(&p, "getJob", &[]);
            let duty = if get(&job, "onDuty").is_some_and(truthy) {
                "On Duty"
            } else {
                "Off Duty"
            };
            println!(
                "{}, your job is: ^5{}^0 - ^5{}^0 - ^5{}^0",
                tostring(&method1(&p, "getName", &[])),
                get(&job, "name")
                    .map(tostring)
                    .unwrap_or_else(|| "nil".into()),
                get(&job, "grade_label")
                    .map(tostring)
                    .unwrap_or_else(|| "nil".into()),
                duty
            );
        }
    }));
    add(def(&["info"], "info", false, Value::Nil, |p, _, _| {
        if let Some(p) = need(p) {
            let job = method1(&p, "getJob", &[]);
            println!(
                "^2ID: ^5{}^0 | ^2Name: ^5{}^0 | ^2Group: ^5{}^0 | ^2Job: ^5{}^0",
                p.borrow().source,
                tostring(&method1(&p, "getName", &[])),
                tostring(&method1(&p, "getGroup", &[])),
                get(&job, "name")
                    .map(tostring)
                    .unwrap_or_else(|| "nil".into())
            );
        }
    }));
    add(def(
        &["playtime"],
        "playtime",
        false,
        Value::Nil,
        |p, _, _| {
            if let Some(p) = need(p) {
                let t = Num::of(&method1(&p, "getPlayTime", &[]))
                    .map(|n| n.f())
                    .unwrap_or(0.0);
                let days = (t / 86400.0).floor();
                let hours = ((t % 86400.0) / 3600.0).floor();
                let minutes = ((t % 3600.0) / 60.0).floor();
                println!(
                    "Playtime: ^5{}^0 Days | ^5{}^0 Hours | ^5{}^0 Minutes",
                    days as i64, hours as i64, minutes as i64
                );
            }
        },
    ));
    add(def(&["coords"], "coords", false, Value::Nil, |p, _, _| {
        if let Some(p) = need(p) {
            let ped = natives::get_player_ped(p.borrow().source.to_string());
            print_vectors(ped);
        }
    }));
    add(def(&["players"], "players", true, Value::Nil, |_, _, _| {
        let players = player::all();
        println!("^5{}^2 online player(s)^0", players.len());
        for p in players {
            println!(
                "^1[^2ID: ^5{}^0 | ^2Name : ^5{}^0 | ^2Group : ^5{}^0 | ^2Identifier : ^5{}^1]^0\n",
                p.borrow().source,
                tostring(&method1(&p, "getName", &[])),
                tostring(&method1(&p, "getGroup", &[])),
                p.borrow().identifier
            );
        }
    }));
}

fn admin_core_commands() {
    add(def(
        &["setcoords", "tp"],
        "setcoords",
        false,
        suggestion(
            "command_setcoords",
            true,
            vec![
                argument("x", "command_setcoords_x", "coordinate"),
                argument("y", "command_setcoords_y", "coordinate"),
                argument("z", "command_setcoords_z", "coordinate"),
            ],
        ),
        |p, args, _| {
            let Some(p) = need(p) else { return };
            let (x, y, z) = (args.value("x"), args.value("y"), args.value("z"));
            method(
                &p,
                "setCoords",
                &[obj(vec![
                    ("x", x.clone()),
                    ("y", y.clone()),
                    ("z", z.clone()),
                ])],
            );
            admin_log(
                "Set Coordinates /setcoords Triggered!",
                Some(&p),
                vec![
                    field("X Coord", x),
                    field("Y Coord", y),
                    field("Z Coord", z),
                ],
            );
        },
    ));
    add(def(
        &["setjob"],
        "setjob",
        true,
        suggestion(
            "command_setjob",
            true,
            vec![
                player_argument(),
                argument("job", "command_setjob_job", "string"),
                argument("grade", "command_setjob_grade", "number"),
            ],
        ),
        |p, args, show| {
            let (job, grade) = (args.value("job"), args.value("grade"));
            spawn_now(async move {
                registry::wait_for_jobs().await;
                if !registry::does_job_exist(&job, &s(tostring(&grade))) {
                    return show(tr("command_setjob_invalid", &[]));
                }
                let Some(target) = args.player("playerId") else {
                    return;
                };
                method(&target, "setJob", &[job.clone(), grade.clone()]);
                admin_log(
                    "Set Job /setjob Triggered!",
                    p.as_ref(),
                    vec![
                        field("Target", target_name(&target)),
                        field("Job", job),
                        field("Grade", grade),
                    ],
                );
            });
        },
    ));
    add(def(
        &["setgroup"],
        "setgroup",
        true,
        suggestion(
            "command_setgroup",
            true,
            vec![
                player_argument(),
                argument("group", "command_setgroup_group", "string"),
            ],
        ),
        |p, args, _| {
            let mut group = args.value("group");
            if str_of(&group) == Some("superadmin") {
                group = s("admin");
                println!("[^3WARNING^7] ^5Superadmin^7 detected, setting group to ^5admin^7");
            }
            let Some(target) = args.player("playerId") else {
                return;
            };
            method(&target, "setGroup", &[group.clone()]);
            admin_log(
                "/setgroup Triggered!",
                p.as_ref(),
                vec![field("Target", target_name(&target)), field("Group", group)],
            );
        },
    ));
}

#[allow(clippy::too_many_arguments)]
fn account_command(
    names: &'static [&'static str],
    help: &'static str,
    account_help: &'static str,
    amount_help: &'static str,
    invalid: &'static str,
    method_name: &'static str,
    reason: &'static str,
    title: &'static str,
) {
    add(def(
        names,
        names[0],
        true,
        suggestion(
            help,
            true,
            vec![
                player_argument(),
                argument("account", account_help, "string"),
                argument("amount", amount_help, "number"),
            ],
        ),
        move |p, args, show| {
            let Some(target) = args.player("playerId") else {
                return;
            };
            let (account, amount) = (args.value("account"), args.value("amount"));
            if !truthy(&method1(
                &target,
                "getAccount",
                std::slice::from_ref(&account),
            )) {
                return show(tr(invalid, &[]));
            }
            method(
                &target,
                method_name,
                &[account.clone(), amount.clone(), s(reason)],
            );
            admin_log(
                title,
                p.as_ref(),
                vec![
                    field("Target", target_name(&target)),
                    field("Account", account),
                    field("Amount", amount),
                ],
            );
        },
    ));
}

fn account_commands() {
    account_command(
        &["setaccountmoney"],
        "command_setaccountmoney",
        "command_giveaccountmoney_account",
        "command_setaccountmoney_amount",
        "command_giveaccountmoney_invalid",
        "setAccountMoney",
        "Government Grant",
        "Set Account Money /setaccountmoney Triggered!",
    );
    account_command(
        &["giveaccountmoney"],
        "command_giveaccountmoney",
        "command_giveaccountmoney_account",
        "command_giveaccountmoney_amount",
        "command_giveaccountmoney_invalid",
        "addAccountMoney",
        "Government Grant",
        "Give Account Money /giveaccountmoney Triggered!",
    );
    account_command(
        &["removeaccountmoney"],
        "command_removeaccountmoney",
        "command_removeaccountmoney_account",
        "command_removeaccountmoney_amount",
        "command_removeaccountmoney_invalid",
        "removeAccountMoney",
        "Government Tax",
        "Remove Account Money /removeaccountmoney Triggered!",
    );
}

/// A command that sends one event to the target player.
fn target_event(
    names: &'static [&'static str],
    help: &'static str,
    event: &'static str,
    extra: Option<&'static str>,
    title: &'static str,
) {
    add(def(
        names,
        names[0],
        true,
        suggestion(help, true, vec![player_argument()]),
        move |p, args, _| {
            let Some(target) = args.player("playerId") else {
                return;
            };
            let mut event_args = vec![s(event)];
            if let Some(extra) = extra {
                event_args.push(s(extra));
            }
            method(&target, "triggerEvent", &event_args);
            admin_log(
                title,
                p.as_ref(),
                vec![field("Target", target_name(&target))],
            );
        },
    ));
}

fn bucket(source: i64) -> i32 {
    natives::get_player_routing_bucket(source.to_string())
}

fn admin_action_commands() {
    add(def(&["tpm"], "tpm", false, Value::Nil, |p, _, _| {
        let Some(p) = need(p) else { return };
        method(&p, "triggerEvent", &[s("esx:tpm")]);
        admin_log("Admin Teleport /tpm Triggered!", Some(&p), vec![]);
    }));
    add(def(
        &["goto"],
        "goto",
        false,
        suggestion("command_goto", true, vec![player_argument()]),
        |p, args, _| {
            let Some(p) = need(p) else { return };
            let Some(target) = args.player("playerId") else {
                return;
            };
            let coords = method1(&target, "getCoords", &[]);
            let (me, them) = (p.borrow().source, target.borrow().source);
            if bucket(me) != bucket(them) {
                natives::set_player_routing_bucket(me.to_string(), bucket(them));
            }
            method(&p, "setCoords", std::slice::from_ref(&coords));
            admin_log(
                "Admin Teleport /goto Triggered!",
                Some(&p),
                vec![
                    field("Target", target_name(&target)),
                    field("Target Coords", coords),
                ],
            );
        },
    ));
    add(def(
        &["bring"],
        "bring",
        false,
        suggestion("command_bring", true, vec![player_argument()]),
        |p, args, _| {
            let Some(p) = need(p) else { return };
            let Some(target) = args.player("playerId") else {
                return;
            };
            let target_coords = method1(&target, "getCoords", &[]);
            let coords = method1(&p, "getCoords", &[]);
            let (me, them) = (p.borrow().source, target.borrow().source);
            if bucket(them) != bucket(me) {
                natives::set_player_routing_bucket(them.to_string(), bucket(me));
            }
            method(&target, "setCoords", &[coords]);
            admin_log(
                "Admin Teleport /bring Triggered!",
                Some(&p),
                vec![
                    field("Target", target_name(&target)),
                    field("Target Coords", target_coords),
                ],
            );
        },
    ));
    target_event(
        &["kill"],
        "command_kill",
        "esx:killPlayer",
        None,
        "Kill Command /kill Triggered!",
    );
    target_event(
        &["freeze"],
        "command_freeze",
        "esx:freezePlayer",
        Some("freeze"),
        "Admin Freeze /freeze Triggered!",
    );
    target_event(
        &["unfreeze"],
        "command_unfreeze",
        "esx:freezePlayer",
        Some("unfreeze"),
        "Admin UnFreeze /unfreeze Triggered!",
    );
    add(def(&["noclip"], "noclip", false, Value::Nil, |p, _, _| {
        let Some(p) = need(p) else { return };
        method(&p, "triggerEvent", &[s("esx:noclip")]);
        admin_log("Admin NoClip /noclip Triggered!", Some(&p), vec![]);
    }));
    add(def(
        &["setdim", "setbucket"],
        "setdim",
        true,
        suggestion(
            "command_setdim",
            true,
            vec![
                player_argument(),
                argument("dimension", "commandgeneric_dimension", "number"),
            ],
        ),
        |p, args, _| {
            let Some(target) = args.player("playerId") else {
                return;
            };
            let dimension = args.value("dimension");
            let source = target.borrow().source;
            natives::set_player_routing_bucket(
                source.to_string(),
                Num::of(&dimension).map(|n| n.f() as i32).unwrap_or(0),
            );
            admin_log(
                "Admin Set Dim /setdim Triggered!",
                p.as_ref(),
                vec![
                    field("Target", target_name(&target)),
                    field("Dimension", dimension),
                ],
            );
        },
    ));
}

fn inventory_commands() {
    if config_bool("CustomInventory") {
        return;
    }
    let mut give_item = def(
        &["giveitem"],
        "giveitem",
        true,
        suggestion(
            "command_giveitem",
            true,
            vec![
                player_argument(),
                argument("item", "command_giveitem_item", "item"),
                argument("count", "command_giveitem_count", "number"),
            ],
        ),
        |p, args, _| {
            let Some(target) = args.player("playerId") else {
                return;
            };
            let (item, count) = (args.value("item"), args.value("count"));
            method(&target, "addInventoryItem", &[item.clone(), count.clone()]);
            admin_log(
                "Give Item /giveitem Triggered!",
                p.as_ref(),
                vec![
                    field("Target", target_name(&target)),
                    field("Item", item),
                    field("Quantity", count),
                ],
            );
        },
    );
    give_item.validators.push(Validator {
        arg: "count",
        check: positive,
        err: tr(
            "commanderror_argumentmismatch_positive_number",
            &[s("count")],
        ),
    });
    add(give_item);

    add(def(
        &["giveweapon"],
        "giveweapon",
        true,
        suggestion(
            "command_giveweapon",
            true,
            vec![
                player_argument(),
                argument("weapon", "command_giveweapon_weapon", "weapon"),
                argument("ammo", "command_giveweapon_ammo", "number"),
            ],
        ),
        |p, args, show| {
            let Some(target) = args.player("playerId") else {
                return;
            };
            let (weapon, ammo) = (args.value("weapon"), args.value("ammo"));
            if truthy(&method1(
                &target,
                "hasWeapon",
                std::slice::from_ref(&weapon),
            )) {
                return show(tr("command_giveweapon_hasalready", &[]));
            }
            method(&target, "addWeapon", &[weapon.clone(), ammo.clone()]);
            admin_log(
                "Give Weapon /giveweapon Triggered!",
                p.as_ref(),
                vec![
                    field("Target", target_name(&target)),
                    field("Weapon", weapon),
                    field("Ammo", ammo),
                ],
            );
        },
    ));

    let mut give_ammo = def(
        &["giveammo"],
        "giveammo",
        true,
        suggestion(
            "command_giveammo",
            true,
            vec![
                player_argument(),
                argument("weapon", "command_giveammo_weapon", "weapon"),
                argument("ammo", "command_giveammo_ammo", "number"),
            ],
        ),
        |p, args, show| {
            let Some(target) = args.player("playerId") else {
                return;
            };
            let (weapon, ammo) = (args.value("weapon"), args.value("ammo"));
            if !truthy(&method1(
                &target,
                "hasWeapon",
                std::slice::from_ref(&weapon),
            )) {
                return show(tr("command_giveammo_noweapon_found", &[]));
            }
            method(&target, "addWeaponAmmo", &[weapon.clone(), ammo.clone()]);
            admin_log(
                "Give Ammunition /giveammo Triggered!",
                p.as_ref(),
                vec![
                    field("Target", target_name(&target)),
                    field("Weapon", weapon),
                    field("Ammo", ammo),
                ],
            );
        },
    );
    give_ammo.validators.push(Validator {
        arg: "ammo",
        check: positive,
        err: tr(
            "commanderror_argumentmismatch_positive_number",
            &[s("ammo")],
        ),
    });
    add(give_ammo);

    add(def(
        &["giveweaponcomponent"],
        "giveweaponcomponent",
        true,
        suggestion(
            "command_giveweaponcomponent",
            true,
            vec![
                player_argument(),
                argument("weaponName", "command_giveweapon_weapon", "weapon"),
                argument(
                    "componentName",
                    "command_giveweaponcomponent_component",
                    "string",
                ),
            ],
        ),
        |p, args, show| {
            let Some(target) = args.player("playerId") else {
                return;
            };
            let (weapon, component) = (args.value("weaponName"), args.value("componentName"));
            if !truthy(&method1(
                &target,
                "hasWeapon",
                std::slice::from_ref(&weapon),
            )) {
                return show(tr("command_giveweaponcomponent_missingweapon", &[]));
            }
            match weapons::component(&weapon, &component) {
                Ok(Some(_)) => {}
                Ok(None) => return show(tr("command_giveweaponcomponent_invalid", &[])),
                Err(e) => return script_error(&e),
            }
            if truthy(&method1(
                &target,
                "hasWeaponComponent",
                &[weapon.clone(), component.clone()],
            )) {
                return show(tr("command_giveweaponcomponent_hasalready", &[]));
            }
            method(
                &target,
                "addWeaponComponent",
                &[weapon.clone(), component.clone()],
            );
            admin_log(
                "Give Weapon Component /giveweaponcomponent Triggered!",
                p.as_ref(),
                vec![
                    field("Target", target_name(&target)),
                    field("Weapon", weapon),
                    field("Component", component),
                ],
            );
        },
    ));

    add(def(
        &["refreshitems"],
        "refreshitems",
        true,
        help_only("command_refreshitems"),
        |p, _, _| {
            spawn_now(async move {
                let count = match registry::refresh_items().await {
                    Ok(n) => n as i64,
                    Err(e) => return script_error(&e),
                };
                let message = crate::bridge::translate_lower(
                    "command_refreshitems_success",
                    &[Value::from(count)],
                );
                match p {
                    Some(p) => notify(&p, message),
                    None => println!("[^2INFO^7] {message}^7"),
                }
            });
        },
    ));
    add(def(
        &["clearinventory"],
        "clearinventory",
        true,
        suggestion("command_clearinventory", true, vec![player_argument()]),
        |p, args, _| {
            let Some(target) = args.player("playerId") else {
                return;
            };
            let inventory = method1(&target, "getInventory", &[Value::Boolean(true)]);
            for (name, _) in lua::pairs(&inventory) {
                method(&target, "setInventoryItem", &[name, Value::from(0)]);
            }
            let _ =
                events::trigger_event("esx:playerInventoryCleared", &(player::to_value(&target),));
            admin_log(
                "Clear Inventory /clearinventory Triggered!",
                p.as_ref(),
                vec![field("Target", target_name(&target))],
            );
        },
    ));
    add(def(
        &["clearloadout"],
        "clearloadout",
        true,
        suggestion("command_clearloadout", true, vec![player_argument()]),
        |p, args, _| {
            let Some(target) = args.player("playerId") else {
                return;
            };
            let names: Vec<String> = target
                .borrow()
                .loadout
                .iter()
                .map(|w| w.name.clone())
                .collect();
            for name in names.into_iter().rev() {
                method(&target, "removeWeapon", &[s(name)]);
            }
            let _ =
                events::trigger_event("esx:playerLoadoutCleared", &(player::to_value(&target),));
            admin_log(
                "/clearloadout Triggered!",
                p.as_ref(),
                vec![field("Target", target_name(&target))],
            );
        },
    ));
}

fn vehicle_commands() {
    add(def(
        &["car"],
        "car",
        false,
        obj(vec![
            ("help", s(tr("command_car", &[]))),
            ("validate", Value::Boolean(false)),
            (
                "arguments",
                Value::Array(vec![obj(vec![
                    ("name", s("car")),
                    ("validate", Value::Boolean(false)),
                    ("help", s(tr("command_car_car", &[]))),
                    ("type", s("string")),
                ])]),
            ),
        ]),
        |p, args, show| {
            let Some(p) = p else {
                return show("[^1ERROR^7] The xPlayer value is nil".into());
            };
            let source = p.borrow().source;
            let ped = natives::get_player_ped(source.to_string());
            let coords = crate::util::entity_xyz(ped);
            let heading = natives::get_entity_heading(ped);
            let vehicle = natives::get_vehicle_ped_is_in(ped, false);
            let car = match args.value("car") {
                v @ Value::String(_) => v,
                _ => s("adder"),
            };
            if vehicle != 0 {
                natives::delete_entity(vehicle);
            }
            admin_log(
                "Spawn Car /car Triggered!",
                Some(&p),
                vec![field("Vehicle", car.clone())],
            );
            let routing = bucket(source);
            let upgrades = if config_bool("SpawnVehMaxUpgrades") {
                obj(vec![
                    ("plate", s("ADMINCAR")),
                    ("modEngine", Value::from(3)),
                    ("modBrakes", Value::from(2)),
                    ("modTransmission", Value::from(2)),
                    ("modSuspension", Value::from(3)),
                    ("modArmor", Value::Boolean(true)),
                    ("windowTint", Value::from(1)),
                ])
            } else {
                lua::empty()
            };
            spawn_now(async move {
                let net_id = match onesync::spawn_vehicle(
                    &car,
                    coords,
                    heading as f64,
                    upgrades,
                    None,
                )
                .await
                {
                    Ok(Some(id)) => id,
                    Ok(None) => return,
                    Err(e) => return script_error(&e),
                };
                let vehicle = natives::network_get_entity_from_network_id(net_id);
                if routing != 0 {
                    natives::set_entity_routing_bucket(vehicle, routing);
                }
                for _ in 0..100 {
                    wait(0).await;
                    natives::set_ped_into_vehicle(ped, vehicle, -1);
                    if natives::get_vehicle_ped_is_in(ped, false) == vehicle {
                        break;
                    }
                }
                if natives::get_vehicle_ped_is_in(ped, false) != vehicle {
                    show("[^1ERROR^7] The player could not be seated in the vehicle".into());
                }
            });
        },
    ));
    add(def(
        &["cardel", "dv"],
        "cardel",
        false,
        obj(vec![
            ("help", s(tr("command_cardel", &[]))),
            ("validate", Value::Boolean(false)),
            (
                "arguments",
                Value::Array(vec![obj(vec![
                    ("name", s("radius")),
                    ("validate", Value::Boolean(false)),
                    ("help", s(tr("command_cardel_radius", &[]))),
                    ("type", s("number")),
                ])]),
            ),
        ]),
        |p, args, _| {
            let Some(p) = need(p) else { return };
            let ped = natives::get_player_ped(p.borrow().source.to_string());
            let vehicle = natives::get_vehicle_ped_is_in(ped, false);
            if natives::does_entity_exist(vehicle) {
                natives::delete_entity(vehicle);
            }
            let coords = crate::util::entity_xyz(ped);
            let radius = Num::parse(&args.value("radius")).map(Num::f).unwrap_or(5.0);
            for net_id in onesync::vehicles_in_area(coords, radius) {
                let vehicle = natives::network_get_entity_from_network_id(net_id);
                if natives::does_entity_exist(vehicle) {
                    natives::delete_entity(vehicle);
                }
            }
            admin_log("Delete Vehicle /dv Triggered!", Some(&p), vec![]);
        },
    ));
    add(def(
        &["fix", "repair"],
        "fix",
        true,
        obj(vec![
            ("help", s(tr("command_repair", &[]))),
            ("validate", Value::Boolean(false)),
            ("arguments", Value::Array(vec![player_argument()])),
        ]),
        |p, args, show| {
            let Some(target) = args.player("playerId") else {
                return script_error("attempt to index a nil value (local 'xTarget')");
            };
            let ped = natives::get_player_ped(target.borrow().source.to_string());
            let vehicle = natives::get_vehicle_ped_is_in(ped, false);
            if vehicle == 0 || natives::get_ped_in_vehicle_seat(vehicle, -1) != ped {
                return show(tr("not_in_vehicle", &[]));
            }
            method(&target, "triggerEvent", &[s("esx:repairPedVehicle")]);
            if let Some(p) = &p {
                notify(p, tr("command_repair_success", &[]));
            }
            if p.as_ref()
                .is_none_or(|p| p.borrow().source != target.borrow().source)
            {
                notify(&target, tr("command_repair_success_target", &[]));
            }
            admin_log(
                "Fix Vehicle /fix Triggered!",
                p.as_ref(),
                vec![field("Target", target_name(&target))],
            );
        },
    ));
}

/// Registers the commands of es_extended, as its scripts do at start.
pub fn register_builtin() {
    system_commands();
    admin_core_commands();
    account_commands();
    admin_action_commands();
    inventory_commands();
    vehicle_commands();
}

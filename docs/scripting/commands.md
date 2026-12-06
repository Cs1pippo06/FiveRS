---
title: Commands
---

# Commands

```rust
use fivers::prelude::*;

/// `heal 3` in the console, or `/heal 3` in the chat.
#[fivers::command("heal", restricted = true)]
fn heal(source: i32, args: Vec<String>, raw: String) {
    println!("{source} ran {raw:?} with {args:?}");
}
```

A command handler takes up to three parameters, in this order, as in Lua:

1. the source: the player id, or `0` for the server console;
2. the arguments, split on spaces;
3. the raw command line.

It may take fewer: `fn status()` and `fn status(source: i32)` are commands too.

## Restricted commands

A restricted command runs only for players with the ace `command.<name>`, and always from the console:

```text
add_ace group.admin command.heal allow
```

## Registering while the script runs

`commands::register_command(name, restricted, handler)` and `commands::register_command_async` are `RegisterCommand`. The handler takes the same parameters as with the macro.

```rust
commands::register_command("uptime", false, |source: i32| {
    println!("asked by {source}");
});
```

## Running commands

`commands::execute_command(line)` is `ExecuteCommand`: it runs a console command with the permissions of the resource.

```rust
commands::execute_command("say Server restart in 5 minutes")?;
```

## Replying to a player

A command runs on the server, so a reply to a player goes to their client, for example through the chat resource:

```rust
use serde::Serialize;

#[derive(Serialize)]
struct ChatMessage {
    args: [String; 2],
}

#[fivers::command("ping")]
fn ping(source: i32) -> Result<()> {
    if source == 0 {
        println!("pong");
        return Ok(());
    }
    let message = ChatMessage { args: ["server".into(), "pong".into()] };
    events::trigger_client_event("chat:addMessage", source, &message)
}
```

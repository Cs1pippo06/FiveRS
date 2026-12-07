---
title: Lua, JS and NUI
---

# Lua, JS and NUI

A Rust script talks with Lua and JS scripts as they talk with each other: through events, exports, function references and state bags. The other side does not need to know that it talks to Rust, and values travel between the runtimes in msgpack, as between Lua and JS. A resource can mix languages too: Lua and Rust in one resource talk in the same ways.

## Configuration in Lua, the rest in Rust

A `config.lua` that server owners edit, and the logic in Rust. The Lua file gives the table through an export:

```lua
-- config.lua
Config = {}
Config.debug = true
Config.max_players = 32
Config.shops = {
    { name = 'Ammu-Nation', price = 500 },
    { name = '24/7', price = 20 },
}
Config.spawn = vector3(-1037.0, -2737.0, 20.2)

exports('getConfig', function()
    return Config
end)
```

The Rust script reads it into its own types, with `serde`:

```rust
use fivers::natives::server as natives;
use fivers::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Shop {
    name: String,
    price: u32,
}

#[derive(Deserialize)]
struct Config {
    debug: bool,
    max_players: u32,
    shops: Vec<Shop>,
    spawn: Vector3,
    greeting: Option<String>,   // not in config.lua: None
}

#[fivers::main]
fn main() {
    let resource = natives::get_current_resource_name().unwrap_or_default();
    let config: Config = exports::call_export(&resource, "getConfig", &())
        .expect("reading config.lua");
    println!("{} shops", config.shops.len());
}
```

**List `config.lua` before the module** in the manifest. Scripts start in the order of the manifest: the other way round, the export does not exist yet when `main` runs, and the call fails with `No such export getConfig in resource ...`.

```lua
fx_version 'cerulean'
game 'common'

server_scripts {
    'config.lua',
    'script.wasm',
}
```

A field that `config.lua` does not set fails the read with the name of the field, unless it is an `Option` or has `#[serde(default)]`. The same works with a JSON file, read with `load_resource_file` and `serde_json`: see [KVP and resource files](kvp-and-files.md).

## Events

Each side triggers events that the other handles, as between two Lua scripts:

```lua
-- Lua: to Rust, then from Rust.
TriggerEvent('shop:buy', 'water', { amount = 2 })

AddEventHandler('shop:bought', function(item, total)
    print(item, total)
end)
```

```rust
use fivers::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Order {
    amount: u32,
}

#[fivers::event("shop:buy")]
fn buy(item: String, order: Order) -> Result<()> {
    events::trigger_event("shop:bought", &(item, order.amount * 5))
}
```

A Lua table arrives as a struct, a `HashMap` or a `Vec`, or as a `Value` when its shape is not known in advance; a Rust struct arrives in Lua as a table. [Data types](data-types.md) lists every conversion, and [Events](events.md) covers net events between server and clients.

## Exports

Lua calls a Rust export as any other:

```rust
#[fivers::export]
fn price(item: String) -> u32 {
    if item == "water" { 5 } else { 10 }
}
```

```lua
local p = exports.shop:price('water')
```

and Rust calls the exports of Lua and JS resources:

```rust
let player = 1;
let balance: u32 = exports::call_export("bank", "getBalance", &(player,))?;
```

[Exports](exports.md) has the exports with several results, async exports, and the errors.

## Functions

A Lua function passed to Rust arrives as a `FuncRef`, which Rust calls; a Rust function passed to Lua is a `Callback`, which Lua calls as a function:

```rust
#[fivers::event("shop:ask")]
fn ask(reply: FuncRef) -> Result<()> {
    reply.invoke(&("open",))
}

let on_done = Callback::new(|result: String| println!("{result}"));
events::trigger_event("job:start", &(on_done,))?;
```

```lua
TriggerEvent('shop:ask', function(state) print(state) end)

AddEventHandler('job:start', function(onDone)
    onDone('finished')
end)
```

Rust keeps a `Callback` while Lua or JS still holds it, and lets it go when they collect it. See [Function references](function-references.md).

## State bags

Values in state bags are seen by every resource, whatever its language: `GlobalState.weather` in Lua and `StateBag::global().get("weather")` in Rust read the same value. See [State bags](state-bags.md).

## JS

JS scripts use the same events, exports and functions: `emit('shop:buy', 'water', { amount: 2 })`, `on('shop:bought', ...)`, `exports.shop.price('water')`. A JS object arrives in Rust as a Lua table does.

## NUI

A [client script](../client/bridge.md) drives an HTML page as a Lua client script does, with the same natives. The page and the module go in the manifest, which the resource writes itself:

```lua
fx_version 'cerulean'
game 'gta5'

fivers_client_script 'script.wasm'
client_script 'fivers-client.js'
files {
    'script.wasm',
    'html/index.html',
}
ui_page 'html/index.html'
```

Rust sends messages to the page with `send_nui_message`, and receives its callbacks as events named `__cfx_nui:<name>`: the Lua function `RegisterNUICallback` is these two steps, `RegisterNuiCallbackType` and an event handler.

```rust
use fivers::natives::client as natives;
use fivers::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Pick {
    choice: String,
    count: u32,
}

#[derive(Serialize)]
struct Reply {
    ok: bool,
    total: u32,
}

#[fivers::main]
fn main() {
    natives::register_nui_callback_type("pick");
}

#[fivers::command("menu")]
fn open_menu() {
    natives::set_nui_focus(true, true);
    natives::send_nui_message(r#"{"type":"open","text":"Choose"}"#);
}

/// The page's `fetch('https://<resource>/pick', ...)`.
#[fivers::event("__cfx_nui:pick")]
fn pick(data: Pick, reply: FuncRef) -> Result<()> {
    natives::set_nui_focus(false, false);
    reply.invoke(&(Reply { ok: true, total: data.count * 10 },))
}
```

```html
<script>
  window.addEventListener('message', (e) => {
    if (e.data.type === 'open') { /* show the menu */ }
  });

  async function pick() {
    const r = await fetch(`https://${GetParentResourceName()}/pick`, {
      method: 'POST',
      body: JSON.stringify({ choice: 'red', count: 3 }),
    });
    const reply = await r.json();   // { ok: true, total: 30 }
  }
</script>
```

The body of the request is decoded into `Pick`, and what `reply` receives is the JSON answer of the `fetch`. `send_nui_message` takes JSON text: `serde_json::to_string` makes it from a Rust struct. The page can be made with React or any web framework, as for Lua.

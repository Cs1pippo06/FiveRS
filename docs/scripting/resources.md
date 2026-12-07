---
title: Resources and fxmanifest
---

# Resources and fxmanifest

A Rust resource is a normal FiveM resource: a folder with an `fxmanifest.lua`. The runtime loads every server script whose name ends in `.wasm`, as the Lua runtime loads the `.lua` ones.

## What `cargo fivers build` writes

`cargo fivers build` compiles the crate and writes two files into `<out>/<resource>/`:

- `script.wasm`, the module;
- `fxmanifest.lua`, unless the crate has its own (see below).

It writes nothing else and removes nothing: other files in the resource folder stay as they are. The output folder is `target/fivers` unless `--out` names another one, such as the server's `resources` folder.

## The generated manifest

Without a manifest of its own, the crate gets one written from its `Cargo.toml`:

```toml
[package]
name = "shop"
version = "1.2.0"
description = "The shop of the city"
```

```lua
-- Written by cargo fivers build for the package shop.
fx_version 'cerulean'
game 'common'

description 'The shop of the city'
version '1.2.0'

server_script 'script.wasm'
```

`game 'common'` lets the resource run on any game the server runs, as server scripts do not depend on the game.

## The resource name

The resource is named after the package. To give it another name, set it in `Cargo.toml`:

```toml
[package.metadata.fivers]
resource = "city-shop"
```

The folder is then `<out>/city-shop`, and other resources reach its exports as `exports['city-shop']`.

## Your own manifest

Put an `fxmanifest.lua` next to the crate's `Cargo.toml` and `cargo fivers build` copies it as it is, instead of writing one. It must load the module as `script.wasm`:

```lua
fx_version 'cerulean'
game 'gta5'

author 'Me'
description 'The shop of the city'
version '1.2.0'

dependencies {
    'oxmysql',
}

server_script 'script.wasm'
```

Everything else a manifest can say works as for any resource: `dependencies`, `provide`, metadata read with `GetResourceMetadata`, and so on.

The manifest of a [client script](../client/bridge.md) must keep the three lines that load it through the client bridge, which `cargo fivers build` writes next to the module:

```lua
fivers_client_script 'script.wasm'
client_script 'fivers-client.js'
files { 'script.wasm' }
```

Without them the game does not run the module: `fivers_client_script` tells the bridge which module to load, and `files` sends it to the players.

## Lua and JS next to the module

A resource can hold a Rust module and Lua or JS scripts. Each language runs in its own runtime, and they talk through exports, events and state bags, even inside one resource ([Lua, JS and NUI](lua-js-nui.md) shows each way):

```lua
fx_version 'cerulean'
game 'gta5'

server_scripts {
    'script.wasm',
    'server.lua',
}

client_script 'client.lua'
```

```lua
-- server.lua: calls an export of the Rust module of the same resource.
CreateThread(function()
    Wait(500)
    print(exports[GetCurrentResourceName()]:greet('Bob'))
end)
```

Client scripts, HTML pages and data files are listed in the manifest as usual. `cargo fivers build` does not copy them, so keep them in the resource folder and build into it with `--out`:

```text
my-resource/            the folder in the server's resources
├── fxmanifest.lua      your manifest, also kept next to Cargo.toml
├── script.wasm         written by cargo fivers build --out ...
├── server.lua
├── client.lua
└── html/
```

## One module per resource

A resource loads one `.wasm` module. A second one is refused with `a resource can load only one .wasm module`. Put each Rust script in its own resource, or make one script of them: a crate can have as many modules (`mod`) as it needs.

## Files of the resource

A script has no direct access to the disk: it reads and writes the files of its resource through natives, as Lua does. See [KVP and resource files](kvp-and-files.md).

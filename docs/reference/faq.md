---
title: FAQ
---

# FAQ

## Do I need to know Rust?

To write scripts, yes; to run them, no. A server owner installs the runtime once and runs Rust resources like any others. [From Lua to Rust](../from-lua.md) helps Lua scripters take the step.

## Can Rust and Lua resources work together?

Yes. They call each other through exports, events, function references and state bags, exactly as Lua and JS resources do, and one resource can hold a Rust module and Lua scripts together. See [Resources and fxmanifest](../scripting/resources.md#lua-and-js-next-to-the-module).

## How fast is it?

The fastest of Lua, JS and Rust in every test, on the same server, timed in turns ([Performance](../performance.md)):

- logic and data, such as sorting, searching and distance checks, run up to **32 times faster** than in Lua;
- events, exports, msgpack and JSON run **2 to 4 times faster** than in Lua;
- native calls cost less than in Lua: `GetHashKey` is **1.7 times faster**;
- against JS, Rust is level on building a string and ahead everywhere else;
- [FiveRS oxmysql](https://github.com/Cs1pippo06/FiveRS/tree/main/oxmysql), oxmysql rewritten in Rust, runs 2 to 5 times more queries per second than the original, with 2.6 times less CPU;
- [FiveRS ESX](https://github.com/Cs1pippo06/FiveRS/tree/main/esx), es_extended rewritten in Rust, a beta not fully tested yet, runs the xPlayer methods 1.3 to 3.2 times faster than Lua ESX and lets 100 players join 1.8 times faster.

The more work a script does between its calls to the server, the more it gains.

## Is it safe to run Rust resources from others?

A Rust script can do on the server what a Lua script can: call every server native, change players and entities, and use the files of its resource. Install a Rust resource only if you would install the same resource written in Lua. What the sandbox adds is protection of the server process itself: a buggy or hostile module cannot crash the server or read its memory. See [Security](../server/security.md).

## Can others read my Rust code?

Not the source: a resource holds the compiled module, and no tool turns it back into Rust. A server script's module never leaves the server; a client script's goes to every player, as Lua and JS client scripts do. Someone with the module can still read its text and constants and study what it does, so keep secrets out of it. See [Who can read your code](../scripting/your-code.md).

## Does it work on the client?

As a preview, yes: a client script runs in the JS runtime of the game through the client bridge, which `cargo fivers build` writes next to the module. Game natives, with the generated `fivers::natives::client`, commands, waits and net events work. See [Client scripts](../client/bridge.md).

## Does it work on Linux?

Yes, since 0.12.0: the official Linux server build 38435, with the Linux archive of the release, `fivers-<version>-linux.tar.gz` ([installation](../server/installation.md#linux)). A script is the same `.wasm` file on both: one built on any platform runs on Windows and Linux servers unchanged.

## Can I use crates from crates.io?

Yes, if they build for `wasm32-wasip1` and need no threads, files or sockets of their own: the script reaches the server only through the SDK, and TCP through [`fivers::net`](../scripting/network-and-time.md). `serde_json` is used by the examples.

## Why is my script not starting?

See [Troubleshooting](../server/troubleshooting.md#a-resource-does-not-start). The error is printed on the console when the resource starts.

## Does FiveRS replace Lua?

No. It adds a language next to Lua, JS and C#. Use it where its types, speed and tooling help, and keep Lua where it serves you well.

## Is FiveRS part of FiveM?

No. FiveRS is an independent project, not affiliated with or endorsed by Cfx.re or Rockstar Games.

## Where do I ask for help?

On the [Discord server](https://discord.gg/nQubfkTcus), or in an [issue](https://github.com/Cs1pippo06/FiveRS/issues) on GitHub for a bug. Report security problems privately, as [SECURITY.md](https://github.com/Cs1pippo06/FiveRS/blob/main/SECURITY.md) describes.
